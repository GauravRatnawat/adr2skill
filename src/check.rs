use std::{fs, io, path::Path};

use crate::{owned_by, prepare, source_id};

/// Check local source drift. No writes.
pub fn check_dir(adr_dir: &Path, out: &Path) -> io::Result<Vec<String>> {
    check_dir_with_source(adr_dir, out, None)
}

/// Check with same stable source name used for build.
pub fn check_dir_with_source(
    adr_dir: &Path,
    out: &Path,
    source: Option<&str>,
) -> io::Result<Vec<String>> {
    refuse_link(out)?;
    let skills = prepare(adr_dir)?;
    let source = source_id(adr_dir, source)?;
    let mut drift = Vec::new();
    for (skill, _) in &skills {
        let dir = out.join(&skill.name);
        refuse_link(&dir)?;
        let path = dir.join("SKILL.md");
        refuse_link(&path)?;
        match fs::read_to_string(&path) {
            Ok(text) if !owned_by(&text, &source) => {
                drift.push(format!("edited {}", skill.name));
            }
            Ok(text) => {
                let body = text.rsplit_once("\n<!-- adr2skill:v1:").unwrap().0;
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
    let entries = match fs::read_dir(out) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(drift),
        Err(err) => return Err(err),
    };
    for entry in entries {
        let entry = entry?;
        refuse_link(&entry.path())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type()?.is_dir() || skills.iter().any(|(skill, _)| skill.name == name) {
            continue;
        }
        let path = entry.path().join("SKILL.md");
        refuse_link(&path)?;
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        };
        if text.contains(&format!("\n<!-- adr2skill:v1:{source}:")) {
            let state = if owned_by(&text, &source) {
                "retired"
            } else {
                "edited"
            };
            drift.push(format!("{state} {name}"));
        }
    }
    drift.sort();
    Ok(drift)
}

fn refuse_link(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is link; check needs plain output", path.display()),
        )),
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}
