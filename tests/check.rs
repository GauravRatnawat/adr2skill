use std::{fs, path::Path, process::Command};

const ADR: &str = "---\nstatus: accepted\n---\n# JSON\n\n## Decision\n\nUse JSON.\n";

fn check(adrs: &Path, out: &Path) -> (i32, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .arg("check")
        .arg(adrs)
        .arg(out)
        .output()
        .unwrap();
    (
        run.status.code().unwrap(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        ),
    )
}

#[cfg(unix)]
#[test]
fn check_refuses_linked_output() {
    use std::os::unix::fs::symlink;
    let root = std::env::temp_dir().join(format!("adr2skill-check-links-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::write(adrs.join("0001.md"), ADR).unwrap();
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    let original = fs::read(out.join("json/SKILL.md")).unwrap();
    let alias = root.join("alias");
    symlink(&out, &alias).unwrap();
    assert_eq!(check(&adrs, &alias).0, 1);
    fs::remove_file(&alias).unwrap();
    fs::rename(out.join("json"), root.join("outside")).unwrap();
    symlink(root.join("outside"), out.join("json")).unwrap();
    assert_eq!(check(&adrs, &out).0, 1);
    fs::remove_file(adrs.join("0001.md")).unwrap();
    assert_eq!(check(&adrs, &out).0, 1);
    fs::remove_file(out.join("json")).unwrap();
    fs::create_dir(out.join("json")).unwrap();
    symlink(root.join("outside/SKILL.md"), out.join("json/SKILL.md")).unwrap();
    assert_eq!(check(&adrs, &out).0, 1);
    fs::write(adrs.join("0001.md"), ADR).unwrap();
    assert_eq!(check(&adrs, &out).0, 1);
    assert_eq!(fs::read(root.join("outside/SKILL.md")).unwrap(), original);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn check_flags_edited_retired_output() {
    let root = std::env::temp_dir().join(format!("adr2skill-edited-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    let source = adrs.join("0001.md");
    fs::write(&source, ADR).unwrap();
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    let target = out.join("json/SKILL.md");
    let edited = fs::read_to_string(&target)
        .unwrap()
        .replace("Use JSON.", "Use XML.");
    fs::write(&target, &edited).unwrap();
    assert_eq!(check(&adrs, &out), (1, "edited json\n".into()));
    fs::remove_file(source).unwrap();
    fs::create_dir_all(out.join("other")).unwrap();
    fs::write(out.join("other/SKILL.md"), "Hand skill.\n").unwrap();
    assert_eq!(check(&adrs, &out), (1, "edited json\n".into()));
    assert_eq!(fs::read_to_string(&target).unwrap(), edited);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn check_reports_source_drift_without_writes() {
    let root = std::env::temp_dir().join(format!("adr2skill-check-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    let source = adrs.join("0001.md");
    fs::write(&source, ADR).unwrap();
    assert_eq!(check(&adrs, &out), (1, "missing json\n".into()));
    assert!(!out.exists());
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    let target = out.join("json/SKILL.md");
    let before = fs::read(&target).unwrap();
    assert_eq!(check(&adrs, &out), (0, "Skills current.\n".into()));
    fs::write(&source, ADR.replace("Use JSON.", "Use JSON lines.")).unwrap();
    assert_eq!(check(&adrs, &out), (1, "stale json\n".into()));
    assert_eq!(fs::read(&target).unwrap(), before);
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    assert_eq!(check(&adrs, &out), (0, "Skills current.\n".into()));
    let rebuilt = fs::read(&target).unwrap();
    fs::write(&source, ADR.replace("accepted", "superseded")).unwrap();
    assert_eq!(check(&adrs, &out), (1, "retired json\n".into()));
    assert_eq!(fs::read(&target).unwrap(), rebuilt);
    fs::remove_file(&source).unwrap();
    assert_eq!(check(&adrs, &out), (1, "retired json\n".into()));
    fs::remove_dir_all(root).unwrap();
}
