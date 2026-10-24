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
    text.lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let (expect, prompt) = line
                .split_once(':')
                .ok_or(format!("line {number}: expected `skill-name: prompt`"))?;
            let expect = expect.trim();
            Ok(Case {
                expect: (expect != "none").then(|| expect.to_string()),
                prompt: prompt.trim().to_string(),
            })
        })
        .collect()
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
        let picked = reply
            .trim()
            .trim_matches(['`', '"', '\'', '.'])
            .to_lowercase();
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
