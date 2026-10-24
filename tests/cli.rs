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

#[cfg(unix)]
#[test]
fn eval_drains_model_output_while_feeding_large_prompt() {
    use std::{
        os::unix::fs::PermissionsExt,
        thread,
        time::{Duration, Instant},
    };
    let root = std::env::temp_dir().join(format!("adr2skill-pipes-{}", std::process::id()));
    fs::create_dir_all(root.join("skills/logs")).unwrap();
    fs::write(
        root.join("skills/logs/SKILL.md"),
        format!(
            "---\nname: logs\ndescription: {}\n---\n",
            "x".repeat(524288)
        ),
    )
    .unwrap();
    fs::write(root.join("cases.txt"), "none: fix spelling\n").unwrap();
    let model = root.join("model.sh");
    fs::write(
        &model,
        "#!/bin/sh\ndd if=/dev/zero bs=65536 count=8 2>/dev/null\ncat >/dev/null\necho none\n",
    )
    .unwrap();
    fs::set_permissions(&model, fs::Permissions::from_mode(0o755)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .arg("eval")
        .arg(root.join("skills"))
        .arg(root.join("cases.txt"))
        .arg("--ask")
        .arg(&model)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(status.code(), Some(1));
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("model pipes stuck");
        }
        thread::sleep(Duration::from_millis(10));
    }
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn eval_command_prints_score_and_fails_on_a_miss() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!("adr2skill-eval-{}", std::process::id()));
    let skills = root.join("skills");
    fs::create_dir_all(skills.join("log-as-json")).unwrap();
    fs::write(
        skills.join("log-as-json/SKILL.md"),
        "---\nname: log-as-json\ndescription: logs\n---\n",
    )
    .unwrap();
    let cases = root.join("cases.txt");
    fs::write(&cases, "log-as-json: add a log line\nnone: fix a typo\n").unwrap();
    // Fake model: reads the prompt on stdin, always picks log-as-json.
    let model = root.join("model.sh");
    fs::write(&model, "#!/bin/sh\ncat >/dev/null\necho log-as-json\n").unwrap();
    fs::set_permissions(&model, fs::Permissions::from_mode(0o755)).unwrap();

    let run = Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .args([
            "eval".as_ref(),
            skills.as_os_str(),
            cases.as_os_str(),
            "--ask".as_ref(),
            model.as_os_str(),
        ])
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(
        run.status.code(),
        Some(1),
        "{stdout}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        stdout.contains("MISS expected none, got log-as-json: fix a typo"),
        "{stdout}"
    );
    assert!(stdout.ends_with("1/2 passed\n"), "{stdout}");
    fs::remove_dir_all(&root).unwrap();
}
