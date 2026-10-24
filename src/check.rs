use std::{fs, io, path::Path};

use crate::{prepare, source_id, stale_skills};

/// Check local source drift. No writes.
pub fn check_dir(adr_dir: &Path, out: &Path) -> io::Result<Vec<String>> {
    let skills = prepare(adr_dir)?;
    let source = source_id(adr_dir)?;
    let mut drift = Vec::new();
    for (skill, _) in &skills {
        let path = out.join(&skill.name).join("SKILL.md");
        match fs::read_to_string(&path) {
            Ok(text) => {
                let body = text
                    .rsplit_once("\n<!-- adr2skill:v1:")
                    .map_or(text.as_str(), |(body, _)| body);
                if body != skill.markdown {
                    drift.push(format!("stale {}", skill.name));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                drift.push(format!("missing {}", skill.name));
            }
            Err(err) => return Err(err),
        }
    }
    for path in stale_skills(out, &source, &skills)? {
        let name = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy();
        drift.push(format!("retired {name}"));
    }
    drift.sort();
    Ok(drift)
}
