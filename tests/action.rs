use std::{fs, process::Command};

#[test]
fn action_runner_builds_checks_and_updates_from_another_checkout() {
    let root = std::env::temp_dir().join(format!("adr2skill-action-{}", std::process::id()));
    let adrs = root.join("adr source");
    let out = root.join("skills output");
    fs::create_dir_all(&adrs).unwrap();
    fs::write(adrs.join("0001.md"), "# JSON\n\n## Decision\n\nUse JSON.\n").unwrap();
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/action.sh");
    let run = || {
        Command::new("bash")
            .arg(&script)
            .env("ADR2SKILL_SOURCE_DIR", &adrs)
            .env("ADR2SKILL_SKILLS_DIR", &out)
            .env("ADR2SKILL_SOURCE_ID", "team/architecture")
            .env("ADR2SKILL_BINARY", env!("CARGO_BIN_EXE_adr2skill"))
            .output()
            .unwrap()
    };
    let first = run();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let target = out.join("json/SKILL.md");
    let before = fs::read(&target).unwrap();
    assert!(run().status.success());
    assert_eq!(fs::read(&target).unwrap(), before);
    fs::write(
        adrs.join("0001.md"),
        "# JSON\n\n## Decision\n\nUse JSON lines.\n",
    )
    .unwrap();
    assert!(run().status.success());
    assert_ne!(fs::read(target).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}
