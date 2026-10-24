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

#[test]
fn check_reports_source_drift_without_writes() {
    let root = std::env::temp_dir().join(format!("adr2skill-check-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    let source = adrs.join("0001.md");
    fs::write(&source, ADR).unwrap();
    assert_eq!(check(&adrs, &out), (1, "missing json\n".into()));
    assert!(!out.exists());
    adr2skill::build_dir(&adrs, &out).unwrap();
    let target = out.join("json/SKILL.md");
    let before = fs::read(&target).unwrap();
    assert_eq!(check(&adrs, &out), (0, "Skills current.\n".into()));
    fs::write(&source, ADR.replace("Use JSON.", "Use JSON lines.")).unwrap();
    assert_eq!(check(&adrs, &out), (1, "stale json\n".into()));
    assert_eq!(fs::read(&target).unwrap(), before);
    adr2skill::build_dir(&adrs, &out).unwrap();
    assert_eq!(check(&adrs, &out), (0, "Skills current.\n".into()));
    let rebuilt = fs::read(&target).unwrap();
    fs::write(&source, ADR.replace("accepted", "superseded")).unwrap();
    assert_eq!(check(&adrs, &out), (1, "retired json\n".into()));
    assert_eq!(fs::read(&target).unwrap(), rebuilt);
    fs::remove_file(&source).unwrap();
    assert_eq!(check(&adrs, &out), (1, "retired json\n".into()));
    fs::remove_dir_all(root).unwrap();
}
