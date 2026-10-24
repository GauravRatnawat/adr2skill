use std::{
    fs, io,
    path::{Path, PathBuf},
};

const DECISION_HEADING: &str = "## Decision Outcome";
/// Statuses whose decision an agent must not follow.
const INACTIVE_STATUSES: [&str; 3] = ["superseded", "rejected", "deprecated"];

#[derive(Debug, PartialEq)]
pub struct Skill {
    /// Directory name and frontmatter `name`, slugged from the ADR title.
    pub name: String,
    /// Full `SKILL.md` content.
    pub markdown: String,
}

pub fn to_skill(text: &str) -> Option<Skill> {
    convert(text, "adr")
}

/// `fallback_name` is used when the title has no ASCII letters or digits to slug.
fn convert(text: &str, fallback_name: &str) -> Option<Skill> {
    let (meta, body) = split_frontmatter(text);
    let status = status(meta)
        .or_else(|| status(body))
        .or_else(|| section(body, "## Status").map(|s| first_line(s).to_lowercase()))
        .unwrap_or_default();
    if INACTIVE_STATUSES.iter().any(|s| status.starts_with(s)) {
        return None;
    }
    let topic = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or("adr");
    let decision = decision(body);
    // ponytail: template description, `eval` will measure whether it fires well enough
    let description = format!(
        "Apply when work touches {}. Team decision: {}",
        topic.to_lowercase(),
        first_line(decision)
    );
    let name = Some(slug(topic))
        .filter(|name| !name.is_empty())
        .or_else(|| Some(slug(fallback_name)).filter(|name| !name.is_empty()))
        .unwrap_or_else(|| "adr".to_string());
    let markdown = format!(
        "---\nname: {name}\ndescription: {}\n---\n\n{decision}\n",
        yaml_quoted(&description)
    );
    Some(Skill { name, markdown })
}

/// Write `<out>/<name>/SKILL.md` for every active ADR (`*.md`) in `adr_dir`; return the names written.
pub fn build_dir(adr_dir: &Path, out: &Path) -> io::Result<Vec<String>> {
    let mut paths: Vec<_> = fs::read_dir(adr_dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "md"));
    paths.sort();

    // Convert everything before writing anything, so a clash leaves the output untouched.
    let mut skills: Vec<(Skill, PathBuf)> = Vec::new();
    for path in paths {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        let Some(skill) = convert(&fs::read_to_string(&path)?, &stem) else {
            continue;
        };
        if let Some((_, first)) = skills.iter().find(|(s, _)| s.name == skill.name) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "{} and {} both become skill `{}`; give one a different title",
                    first.display(),
                    path.display(),
                    skill.name
                ),
            ));
        }
        skills.push((skill, path));
    }

    let mut written = Vec::new();
    for (skill, _) in skills {
        let dir = out.join(&skill.name);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("SKILL.md"), skill.markdown)?;
        written.push(skill.name);
    }
    Ok(written)
}

fn first_line(section: &str) -> &str {
    section
        .lines()
        .skip(1)
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// A YAML double-quoted scalar, so `: ` and quotes inside the text stay valid.
fn yaml_quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The frontmatter between leading `---` fences, and the body after it.
fn split_frontmatter(text: &str) -> (&str, &str) {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .unwrap_or(("", text))
}

/// The first `status:` line, lowercased. Accepts YAML (`status: x`) and list items (`* Status: x`).
fn status(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim_start_matches(['*', '-', ' ']).to_lowercase();
        line.strip_prefix("status:").map(|s| s.trim().to_string())
    })
}

/// The text under `heading` (heading line included), up to the next `##` heading.
fn section<'a>(body: &'a str, heading: &str) -> Option<&'a str> {
    let start = body.match_indices(heading).map(|(i, _)| i).find(|&i| {
        (i == 0 || body[..i].ends_with('\n')) && body[i + heading.len()..].starts_with(['\n', '\r'])
    })?;
    let rest = &body[start..];
    let end = rest[heading.len()..]
        .find("\n## ")
        .map_or(rest.len(), |i| i + heading.len());
    Some(rest[..end].trim())
}

/// The Decision Outcome section, its `###` subsections included, up to the next `##` heading.
fn decision(body: &str) -> &str {
    let Some(start) = body.find(DECISION_HEADING) else {
        return body.trim();
    };
    let section = &body[start..];
    let end = section[DECISION_HEADING.len()..]
        .find("\n## ")
        .map_or(section.len(), |i| i + DECISION_HEADING.len());
    section[..end].trim()
}

fn slug(title: &str) -> String {
    title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
