use std::{fs, path::Path, process::Command};

fn run(command: &str, input: &Path, out: &Path, source: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .arg(command)
        .arg(input)
        .arg(out)
        .args(["--source", source])
        .output()
        .unwrap()
}

#[test]
fn blank_source_names_fail_without_output_changes() {
    let root = std::env::temp_dir().join(format!("adr2skill-blank-source-{}", std::process::id()));
    let input = root.join("adr");
    let out = root.join("skills");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("0001.md"), "# JSON\n\nUse JSON.\n").unwrap();
    for source in ["", "   ", "\n"] {
        let built = run("build", &input, &out, source);
        assert_eq!(built.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&built.stderr).contains("source name empty"));
        assert!(!out.exists());
        assert_eq!(run("check", &input, &out, source).status.code(), Some(1));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn named_source_survives_checkout_moves_and_retirement() {
    let root = std::env::temp_dir().join(format!("adr2skill-named-{}", std::process::id()));
    let first = root.join("first");
    let second = root.join("second");
    let out = root.join("skills");
    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(&second).unwrap();
    let adr = "# JSON\n\n## Decision\n\nUse JSON.\n";
    fs::write(first.join("0001.md"), adr).unwrap();
    fs::write(second.join("0001.md"), adr).unwrap();
    let built = run("build", &first, &out, "team/architecture");
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let target = out.join("json/SKILL.md");
    let before = fs::read(&target).unwrap();
    assert!(
        run("check", &second, &out, "team/architecture")
            .status
            .success()
    );
    assert!(!run("check", &second, &out, "other/source").status.success());
    fs::write(
        second.join("0001.md"),
        adr.replace("Use JSON.", "Use JSON lines."),
    )
    .unwrap();
    assert!(
        !run("check", &second, &out, "team/architecture")
            .status
            .success()
    );
    assert!(
        run("build", &second, &out, "team/architecture")
            .status
            .success()
    );
    assert_ne!(fs::read(&target).unwrap(), before);
    fs::remove_file(second.join("0001.md")).unwrap();
    assert!(
        !run("check", &second, &out, "team/architecture")
            .status
            .success()
    );
    assert!(
        run("build", &second, &out, "team/architecture")
            .status
            .success()
    );
    assert!(!target.exists());
    fs::remove_dir_all(root).unwrap();
}
