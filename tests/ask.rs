#![cfg(unix)]

use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn ask_preserves_quoted_paths_arguments_and_empty_values() {
    let root = std::env::temp_dir().join(format!("adr2skill-quoted-{}", std::process::id()));
    fs::create_dir_all(root.join("skills/logs")).unwrap();
    fs::write(
        root.join("skills/logs/SKILL.md"),
        "---\nname: logs\ndescription: log rules\n---\n",
    )
    .unwrap();
    fs::write(root.join("cases.txt"), "none: fix spelling\n").unwrap();
    let model = root.join("model with spaces.sh");
    fs::write(&model, "#!/bin/sh\n[ \"$#\" -eq 5 ] || exit 9\n[ \"$1\" = 'two words' ] || exit 9\n[ \"$2\" = 'single quoted' ] || exit 9\n[ \"$3\" = '' ] || exit 9\n[ \"$4\" = 'plain word' ] || exit 9\n[ \"$5\" = '$HOME; echo nope' ] || exit 9\ncat >/dev/null\necho none\n").unwrap();
    fs::set_permissions(&model, fs::Permissions::from_mode(0o755)).unwrap();

    let ask = format!(
        "'{}' \"two words\" 'single quoted' '' plain\\ word '$HOME; echo nope'",
        model.display()
    );
    let run = Command::new(env!("CARGO_BIN_EXE_adr2skill"))
        .arg("eval")
        .arg(root.join("skills"))
        .arg(root.join("cases.txt"))
        .arg("--ask")
        .arg(ask)
        .output()
        .unwrap();

    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "1/1 passed\n");
    fs::remove_dir_all(root).unwrap();
}
