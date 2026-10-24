const DECISION_HEADING: &str = "## Decision Outcome";

pub fn to_skill(text: &str) -> Option<String> {
    let (meta, body) = split_frontmatter(text);
    if status(meta).starts_with("superseded") {
        return None;
    }
    let topic = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or("adr");
    Some(format!("---\nname: {}\n---\n\n{}\n", slug(topic), decision(body)))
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
