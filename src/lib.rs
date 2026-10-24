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
    let (meta, body) = split_frontmatter(text);
    let status = status(meta);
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
    let name = slug(topic);
    let markdown = format!(
        "---\nname: {name}\ndescription: {}\n---\n\n{decision}\n",
        yaml_quoted(&description)
    );
    Some(Skill { name, markdown })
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

fn status(meta: &str) -> &str {
    meta.lines()
        .find_map(|line| line.strip_prefix("status:"))
        .map(str::trim)
        .unwrap_or("")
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
