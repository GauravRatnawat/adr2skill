//! Measure whether skill descriptions make a model pick the right skill.

#[derive(Debug, PartialEq)]
pub struct Case {
    /// Skill the model should pick, or `None` when no skill applies.
    pub expect: Option<String>,
    pub prompt: String,
}

/// One `expected-skill: prompt` per line; `none:` for prompts that should load no skill.
/// Blank lines and `#` comments are skipped.
pub fn parse_cases(text: &str) -> Result<Vec<Case>, String> {
    let cases: Vec<Case> = text
        .lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let (expect, prompt) = line
                .split_once(':')
                .ok_or(format!("line {number}: expected `skill-name: prompt`"))?;
            let expect = expect.trim();
            if expect.is_empty() || prompt.trim().is_empty() {
                return Err(format!("line {number}: skill and prompt both needed"));
            }
            Ok(Case {
                expect: (expect != "none").then(|| expect.to_string()),
                prompt: prompt.trim().to_string(),
            })
        })
        .collect::<Result<_, _>>()?;
    if cases.is_empty() {
        return Err("need at least one eval case".into());
    }
    Ok(cases)
}

#[derive(Debug, PartialEq)]
pub struct Report {
    pub passed: usize,
    pub total: usize,
    /// One line per miss: what was expected, what the model picked, and the prompt.
    pub misses: Vec<String>,
}

/// Ask the model, once per case, which skill it would load; `ask` sends a prompt and returns the reply.
pub fn evaluate(
    skills: &[(String, String)],
    cases: &[Case],
    mut ask: impl FnMut(&str) -> std::io::Result<String>,
) -> std::io::Result<Report> {
    if cases.is_empty()
        || cases.iter().any(|case| {
            case.prompt.trim().is_empty()
                || case
                    .expect
                    .as_ref()
                    .is_some_and(|expected| !skills.iter().any(|(name, _)| name == expected))
        })
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "need valid cases with known skill names",
        ));
    }
    let catalogue: String = skills
        .iter()
        .map(|(name, description)| format!("- {name}: {description}\n"))
        .collect();
    let mut report = Report {
        passed: 0,
        total: cases.len(),
        misses: Vec::new(),
    };
    for case in cases {
        // ponytail: simulates routing from names + descriptions, not a real agent session
        let reply = ask(&format!(
            "You are a coding agent. These skills are available:\n{catalogue}\n\
             Task: {}\n\n\
             Which ONE skill would you load before starting? Reply with its exact name, or `none`.",
            case.prompt
        ))?;
        let picked = picked_skill(&reply, skills)?;
        let expected = case.expect.as_deref().unwrap_or("none");
        if picked == expected {
            report.passed += 1;
        } else {
            report.misses.push(format!(
                "expected {expected}, got {picked}: {}",
                case.prompt
            ));
        }
    }
    Ok(report)
}

/// Accept one exact choice. Bad reply must not count as `none`.
fn picked_skill(reply: &str, skills: &[(String, String)]) -> std::io::Result<String> {
    let picked = reply.trim().trim_matches(['`', '"', '\'']).to_lowercase();
    if picked == "none" || skills.iter().any(|(name, _)| name == &picked) {
        return Ok(picked);
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "model reply must name one known skill or none",
    ))
}

/// `(name, description)` for every `<dir>/<skill>/SKILL.md`, sorted by folder. The description is kept
/// raw (quotes included); the model reads it fine either way.
pub fn read_skills(dir: &std::path::Path) -> std::io::Result<Vec<(String, String)>> {
    let mut folders: Vec<_> = std::fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    folders.sort();
    let mut skills = Vec::new();
    for folder in folders {
        if !folder.is_dir() {
            continue;
        }
        let path = folder.join("SKILL.md");
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        };
        let (meta, _) = crate::split_frontmatter(&text);
        let field = |key: &str| {
            meta.lines()
                .find_map(|line| line.strip_prefix(key))
                .map(|value| value.trim().to_string())
        };
        let name = field("name:").filter(|s| !s.is_empty());
        let description = field("description:").filter(|s| !s.is_empty());
        let (Some(name), Some(description)) = (name, description) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{}: need skill name and description", path.display()),
            ));
        };
        skills.push((name, description));
    }
    if skills.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "no skills found",
        ));
    }
    Ok(skills)
}
