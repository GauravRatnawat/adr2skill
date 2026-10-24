use std::{fs, process::Command};

const ADR: &str = "---\nstatus: accepted\n---\n# Log as JSON\n\n## Decision Outcome\n\nChosen option: \"JSON lines\".\n";

#[test]
fn build_command_writes_skills_and_prints_their_names() {
    let root = std::env::temp_dir().join(format!("adr2skill-cli-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::write(adrs.join("0001-log.md"), ADR).unwrap();

    let run = Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .args(["build".as_ref(), adrs.as_os_str(), out.as_os_str()])
        .output()
        .unwrap();

    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "log-as-json\n");
    assert!(out.join("log-as-json/SKILL.md").is_file());
    fs::remove_dir_all(&root).unwrap();
}
