use std::{fs, process::Command};

#[cfg(unix)]
#[test]
fn action_runner_runs_project_adapter_and_gates() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("adr2skill-adapter-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let adapter = root.join("adapter.py");
    fs::write(&adapter, "import pathlib, sys\nargs=sys.argv[1:]\nassert '--generator-revision' in args\nassert '--upstream' in args\npathlib.Path('calls.txt').open('a').write(('check' if '--check' in args else 'build') + '\\n')\n").unwrap();
    let apm = root.join("apm");
    fs::write(&apm, "#!/bin/sh\n[ \"$1\" = run ] && [ \"$2\" = check ] || exit 9\nprintf 'gates\\n' >> calls.txt\n").unwrap();
    fs::set_permissions(&apm, fs::Permissions::from_mode(0o755)).unwrap();
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/action.sh");
    let result = Command::new("bash")
        .arg(script)
        .current_dir(&root)
        .env(
            "PATH",
            format!("{}:{}", root.display(), std::env::var("PATH").unwrap()),
        )
        .env("ADR2SKILL_SOURCE_DIR", &root)
        .env("ADR2SKILL_SOURCE_ID", "team/architecture")
        .env("ADR2SKILL_SKILLS_DIR", root.join("output"))
        .env("ADR2SKILL_BINARY", env!("CARGO_BIN_EXE_adr2skill"))
        .env("ADR2SKILL_ADAPTER", &adapter)
        .env("ADR2SKILL_REPO_DIR", &root)
        .env("ADR2SKILL_REVISION", "a".repeat(40))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(root.join("calls.txt")).unwrap(),
        "build\ncheck\ngates\n"
    );
    fs::remove_dir_all(root).unwrap();
}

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
