mod check;
pub mod eval;
pub use check::check_dir;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Statuses whose decision an agent must not follow.
const INACTIVE_STATUSES: [&str; 3] = ["superseded", "rejected", "deprecated"];
const MAX_SKILL_NAME_LEN: usize = 64;
/// Agent skill spec caps `description` at 1024 characters.
const MAX_DESCRIPTION_LEN: usize = 1024;

#[derive(Debug, PartialEq)]
pub struct Skill {
    /// Directory name and frontmatter `name`, slugged from the ADR title.
    pub name: String,
    /// Full `SKILL.md` content.
    pub markdown: String,
}

pub fn to_skill(text: &str) -> Option<Skill> {
    parse(text, "adr").map(|adr| single_skill(&adr))
}

/// One active ADR, reduced to what a skill needs.
struct Adr {
    name: String,
    topic: String,
    decision: String,
    tags: Vec<String>,
}

/// `fallback_name` is used when the title has no ASCII letters or digits to slug.
fn parse(text: &str, fallback_name: &str) -> Option<Adr> {
    let (meta, body) = split_frontmatter(text);
    let status = status(meta)
        .or_else(|| body_status(body))
        .or_else(|| header_cell(body, "status").map(|cell| normalized_status(&chosen(&cell))))
        .unwrap_or_default();
    if INACTIVE_STATUSES.iter().any(|s| status.starts_with(s)) {
        return None;
    }
    let topic = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(strip_number)
        .unwrap_or("adr")
        .to_string();
    let name = Some(slug(&topic))
        .filter(|name| !name.is_empty())
        .or_else(|| Some(slug(fallback_name)).filter(|name| !name.is_empty()))
        .unwrap_or_else(|| "adr".to_string());
    Some(Adr {
        name,
        decision: decision(body),
        topic,
        tags: Some(tags(meta))
            .filter(|tags| !tags.is_empty())
            .unwrap_or_else(|| header_topics(body)),
    })
}

fn single_skill(adr: &Adr) -> Skill {
    // ponytail: template description, `eval` will measure whether it fires well enough
    let description = format!(
        "Apply when work touches {}. Team decision: {}",
        adr.topic.to_lowercase(),
        first_line(&adr.decision)
    );
    Skill {
        name: adr.name.clone(),
        markdown: skill_markdown(&adr.name, &description, &adr.decision),
    }
}

/// All ADRs sharing `tag`, one `#` section each, in filename order.
fn group_skill(tag: &str, members: &[&Adr]) -> Skill {
    let topics = members
        .iter()
        .map(|adr| adr.topic.to_lowercase())
        .collect::<Vec<_>>()
        .join("; ");
    let description: String = format!("Apply when work touches {tag}. Team decisions: {topics}")
        .chars()
        .take(MAX_DESCRIPTION_LEN)
        .collect();
    let body = members
        .iter()
        .map(|adr| match adr.decision.starts_with("# ") {
            // Whole-body fallback already carries its title.
            true => adr.decision.clone(),
            false => format!("# {}\n\n{}", adr.topic, adr.decision),
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    Skill {
        name: tag.to_string(),
        markdown: skill_markdown(tag, &description, &body),
    }
}

fn skill_markdown(name: &str, description: &str, body: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: {}\n---\n\n{body}\n",
        yaml_quoted(description)
    )
}

/// Front matter `tags: [a, b]`, `tags: a, b` or a `- a` list, slugged and deduplicated.
fn tags(meta: &str) -> Vec<String> {
    let mut lines = meta.lines();
    while let Some(line) = lines.next() {
        let Some(rest) = line
            .strip_prefix("tags:")
            .map(|rest| without_comment(rest).trim())
        else {
            continue;
        };
        let items: Vec<&str> = match rest.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            Some(inner) => inner.split(',').collect(),
            None if rest.is_empty() => lines
                .map_while(|l| l.trim_start().strip_prefix("- ").map(without_comment))
                .collect(),
            None => rest.split(',').collect(),
        };
        let mut tags: Vec<String> = Vec::new();
        for tag in items
            .iter()
            .map(|t| slug(t.trim().trim_matches(['"', '\''])))
        {
            if !tag.is_empty() && !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        return tags;
    }
    Vec::new()
}

/// Header table row `| Key | value |` before the first `##` heading; key matched case-insensitively.
/// Escaped pipes (`\|`) stay inside the cell.
fn header_cell(body: &str, key: &str) -> Option<String> {
    body.lines()
        .map(str::trim)
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| line.starts_with('|'))
        .find_map(|line| {
            let cells: Vec<String> = line
                .replace("\\|", "\u{0}")
                .split('|')
                .map(|cell| cell.trim().replace('\u{0}', "|"))
                .collect();
            match cells.as_slice() {
                [_, k, v, ..] if k.eq_ignore_ascii_case(key) => Some(v.clone()),
                _ => None,
            }
        })
}

/// Choice row `Draft | **Accepted** | Superseded` picks the bold option; plain value stays.
fn chosen(cell: &str) -> String {
    cell.split_once("**")
        .and_then(|(_, rest)| rest.split_once("**"))
        .map_or(cell, |(bold, _)| bold)
        .to_string()
}

/// Header table `| Topic | a, b |` groups ADRs like front matter tags. `Tags` row stays category data.
fn header_topics(body: &str) -> Vec<String> {
    let mut topics: Vec<String> = Vec::new();
    for topic in header_cell(body, "topic")
        .unwrap_or_default()
        .split(',')
        .map(slug)
    {
        if !topic.is_empty() && !topics.contains(&topic) {
            topics.push(topic);
        }
    }
    topics
}

/// YAML comment starts at ` #`; `c#` inside a value stays.
fn without_comment(value: &str) -> &str {
    value.split_once(" #").map_or(value, |(kept, _)| kept)
}

/// Write `<out>/<name>/SKILL.md` for every active ADR (`*.md`) in `adr_dir`; return the names written.
/// `source` names the ADR set so ownership survives checkout moves; `None` uses the folder path.
pub fn build_dir(adr_dir: &Path, out: &Path, source: Option<&str>) -> io::Result<Vec<String>> {
    match fs::symlink_metadata(out) {
        Ok(meta) if !meta.is_dir() => return Err(output_collision(out)),
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    let skills = prepare(adr_dir)?;
    let source = source_id(adr_dir, source)?;
    write_skills(out, &source, skills)
}

fn prepare(adr_dir: &Path) -> io::Result<Vec<(Skill, PathBuf)>> {
    let mut paths: Vec<_> = fs::read_dir(adr_dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "md"));
    paths.sort();

    let mut adrs: Vec<(Adr, PathBuf, String)> = Vec::new();
    for path in paths {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        let text = fs::read_to_string(&path)?;
        if let Some(adr) = parse(&text, &stem) {
            adrs.push((adr, path, text));
        }
    }

    // Untagged ADR keeps own skill; each tag collects its ADRs into one.
    let mut units: Vec<(Skill, Vec<usize>)> = Vec::new();
    let mut groups: std::collections::BTreeMap<&str, Vec<usize>> = Default::default();
    for (i, (adr, path, _)) in adrs.iter().enumerate() {
        // Group metadata joins member names with `, `, so a comma would make the list ambiguous.
        if !adr.tags.is_empty()
            && path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().contains(','))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} has comma in name; rename tagged ADR", path.display()),
            ));
        }
        if adr.tags.is_empty() {
            units.push((single_skill(adr), vec![i]));
        }
        for tag in &adr.tags {
            groups.entry(tag).or_default().push(i);
        }
    }
    for (tag, members) in groups {
        let refs: Vec<&Adr> = members.iter().map(|&i| &adrs[i].0).collect();
        units.push((group_skill(tag, &refs), members));
    }

    // Convert everything before writing anything, so a clash leaves the output untouched.
    let mut skills: Vec<(Skill, PathBuf)> = Vec::new();
    for (mut skill, members) in units {
        let (files, hashes): (Vec<_>, Vec<_>) = members
            .iter()
            .map(|&i| {
                let (_, path, text) = &adrs[i];
                let file = path.file_name().unwrap().to_string_lossy().into_owned();
                (file, format!("fnv1a64:{:016x}", checksum(text)))
            })
            .unzip();
        let metadata = format!(
            "\nmetadata:\n  adr2skill-source: {}\n  adr2skill-source-hash: \"{}\"\n  adr2skill-generator: \"{}\"\n---\n",
            yaml_quoted(&files.join(", ")),
            hashes.join(", "),
            env!("CARGO_PKG_VERSION")
        );
        skill.markdown = skill.markdown.replacen("\n---\n", &metadata, 1);
        let path = adrs[members[0]].1.clone();
        if let Some((_, first)) = skills.iter().find(|(s, _)| s.name == skill.name) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "{} and {} both become skill `{}`; change a title or tag",
                    first.display(),
                    path.display(),
                    skill.name
                ),
            ));
        }
        skills.push((skill, path));
    }

    Ok(skills)
}

fn source_id(adr_dir: &Path, source: Option<&str>) -> io::Result<String> {
    if let Some(name) = source {
        if name.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "source name empty",
            ));
        }
        return Ok(format!("named-{}", hex(name.as_bytes())));
    }
    Ok(hex(fs::canonicalize(adr_dir)?
        .as_os_str()
        .as_encoded_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn write_skills(
    out: &Path,
    source: &str,
    skills: Vec<(Skill, PathBuf)>,
) -> io::Result<Vec<String>> {
    for (skill, _) in &skills {
        let dir = out.join(&skill.name);
        match fs::symlink_metadata(&dir) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(output_collision(&dir)),
        }
        let path = dir.join("SKILL.md");
        let is_owned = fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file())
            && fs::read(&path).is_ok_and(|bytes| {
                std::str::from_utf8(&bytes).is_ok_and(|text| owned_by(text, source))
            });
        if !is_owned {
            return Err(output_collision(&path));
        }
    }
    let stale = stale_skills(out, source, &skills)?;
    let mut written = Vec::new();
    for (skill, _) in skills {
        let dir = out.join(&skill.name);
        fs::create_dir_all(&dir)?;
        let markdown = format!(
            "{}\n<!-- adr2skill:v1:{}:{:016x} -->\n",
            skill.markdown,
            source,
            checksum(&skill.markdown)
        );
        fs::write(dir.join("SKILL.md"), markdown)?;
        written.push(skill.name);
    }
    for path in stale {
        fs::remove_file(&path)?;
        let dir = path.parent().expect("skill has parent");
        if fs::read_dir(dir)?.next().is_none() {
            fs::remove_dir(dir)?;
        }
    }
    Ok(written)
}

fn output_collision(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("{} not untouched skill from this source", path.display()),
    )
}

fn checksum(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

fn owned_by(markdown: &str, source: &str) -> bool {
    let Some((body, marker)) = markdown.rsplit_once("\n<!-- adr2skill:v1:") else {
        return false;
    };
    marker == format!("{source}:{:016x} -->\n", checksum(body))
}

fn stale_skills(out: &Path, source: &str, skills: &[(Skill, PathBuf)]) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(out) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err),
    };
    let mut stale = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir()
            || skills
                .iter()
                .any(|(skill, _)| entry.file_name() == skill.name.as_str())
        {
            continue;
        }
        let path = entry.path().join("SKILL.md");
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => continue,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
        let bytes = fs::read(&path)?;
        if std::str::from_utf8(&bytes).is_ok_and(|text| owned_by(text, source)) {
            stale.push(path);
        }
    }
    Ok(stale)
}

/// The first line of prose, skipping headings and blank lines.
fn first_line(section: &str) -> &str {
    section
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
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
pub(crate) fn split_frontmatter(text: &str) -> (&str, &str) {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .unwrap_or(("", text))
}

/// The first `status:` line, lowercased. Accepts YAML (`status: x`) and list items (`* Status: x`).
fn status(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim_start_matches(['*', '-', ' ']).to_lowercase();
        line.strip_prefix("status:").map(normalized_status)
    })
}

fn normalized_status(text: &str) -> String {
    text.trim().trim_start_matches(['\'', '"']).to_lowercase()
}

fn body_status(body: &str) -> Option<String> {
    let mut fence: Option<(u8, usize)> = None;
    let mut in_status = false;
    let mut in_header = true;
    let mut header_status = None;
    for line in body.lines().map(str::trim) {
        let marker = line.as_bytes().first().copied().unwrap_or_default();
        let count = line.bytes().take_while(|byte| *byte == marker).count();
        if let Some((open, length)) = fence {
            if marker == open && count >= length && line[count..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        if matches!(marker, b'`' | b'~') && count >= 3 {
            fence = Some((marker, count));
            continue;
        }
        if line.starts_with("## ") {
            in_header = false;
            in_status = line == "## Status";
            continue;
        }
        if in_status && !line.is_empty() && !line.starts_with('#') {
            return Some(normalized_status(line));
        }
        if in_header && header_status.is_none() {
            header_status = status(line);
        }
    }
    header_status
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

/// MADR `## Decision Outcome` (with its `###` subsections), else Nygard `## Decision` plus
/// `## Consequences`, else the Y-statement paragraph, else the whole body.
fn decision(body: &str) -> String {
    if let Some(outcome) = section(body, "## Decision Outcome") {
        return outcome.to_string();
    }
    match section(body, "## Decision") {
        Some(decision) => match section(body, "## Consequences") {
            Some(consequences) => format!("{decision}\n\n{consequences}"),
            None => decision.to_string(),
        },
        None => y_statement(body).unwrap_or(body.trim()).to_string(),
    }
}

/// The paragraph shaped "In the context of ..., facing ..., we decided for ...".
fn y_statement(body: &str) -> Option<&str> {
    body.split("\n\n")
        .map(str::trim)
        .find(|p| p.to_lowercase().contains("we decided for"))
}

/// `2. Use PostgreSQL` and `ADR-0002: Use PostgreSQL` become `Use PostgreSQL`;
/// `2FA for admins` stays as is.
fn strip_number(title: &str) -> &str {
    let unprefixed = title
        .get(..3)
        .filter(|head| head.eq_ignore_ascii_case("adr"))
        .map_or(title, |_| title[3..].trim_start_matches(['-', ' ']));
    let rest = unprefixed.trim_start_matches(|c: char| c.is_ascii_digit());
    match rest.strip_prefix(". ").or_else(|| rest.strip_prefix(": ")) {
        Some(stripped) if rest.len() < unprefixed.len() => stripped,
        _ => title,
    }
}

fn slug(title: &str) -> String {
    let name = title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if name.len() <= MAX_SKILL_NAME_LEN {
        return name;
    }
    // Cut at the last whole word; one giant word still gets a hard cut.
    let cut = &name[..MAX_SKILL_NAME_LEN + 1];
    cut.rfind('-')
        .map_or(&name[..MAX_SKILL_NAME_LEN], |end| &cut[..end])
        .to_string()
}
