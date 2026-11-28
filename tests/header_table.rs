use std::fs;

use adr2skill::{build_dir, to_skill};

/// ADR with Status, Tags and optional Topic in a header table, like the IMTF template.
fn table_adr(title: &str, status: &str, tags: &str, topic: Option<&str>) -> String {
    let topic = topic.map_or(String::new(), |t| format!("| Topic  | {t} |\n"));
    format!(
        "# {title}\n\n| Field  | Value |\n| ------ | ----- |\n| Status | {status} |\n| Tags   | {tags} |\n{topic}\n## Decision\n\nDo the thing.\n"
    )
}

#[test]
fn bold_superseded_in_header_table_produces_no_skill() {
    let text = table_adr(
        "ADR-0004: Old way",
        r"In-Progress \| In-Review \| Accepted \| **Superseded**",
        "process",
        None,
    );
    assert_eq!(to_skill(&text), None);
}

#[test]
fn bold_accepted_in_header_table_produces_skill() {
    let text = table_adr(
        "ADR-0004: New way",
        r"In-Progress \| In-Review \| **Accepted** \| Superseded",
        "process",
        None,
    );
    assert!(to_skill(&text).is_some());
}

#[test]
fn adr_number_prefix_is_dropped_from_name() {
    let skill = to_skill(&table_adr(
        "ADR-0003: PR naming convention",
        "**Accepted**",
        "process",
        None,
    ))
    .unwrap();
    assert_eq!(skill.name, "pr-naming-convention");
}

#[test]
fn long_name_is_cut_at_a_whole_word() {
    let skill = to_skill(&table_adr(
        "ADR-0006: Adopt RustFS as a MinIO Replacement for Local Development and CI/CD",
        "**Accepted**",
        "guideline",
        None,
    ))
    .unwrap();
    assert_eq!(
        skill.name,
        "adopt-rustfs-as-a-minio-replacement-for-local-development-and-ci"
    );
    assert!(skill.name.len() <= 64);
}

#[test]
fn header_topic_groups_adrs_and_tags_row_does_not() {
    let root = std::env::temp_dir().join(format!("adr2skill-header-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let adrs = root.join("adrs");
    fs::create_dir_all(&adrs).unwrap();
    let accepted = "**Accepted**";
    let files = [
        (
            "0001-a.md",
            "ADR-0001: Record decisions",
            Some("git-process"),
        ),
        ("0002-b.md", "ADR-0002: PR naming", Some("git-process")),
        ("0003-c.md", "ADR-0003: Presigned URLs", None),
    ];
    for (file, title, topic) in files {
        fs::write(
            adrs.join(file),
            table_adr(title, accepted, "guideline", topic),
        )
        .unwrap();
    }

    let mut names = build_dir(&adrs, &root.join("skills"), Some("t")).unwrap();
    names.sort();

    // Shared `guideline` tag row must not merge all three.
    assert_eq!(names, ["git-process", "presigned-urls"]);
    let group = fs::read_to_string(root.join("skills/git-process/SKILL.md")).unwrap();
    assert!(group.contains("# Record decisions") && group.contains("# PR naming"));
    let _ = fs::remove_dir_all(&root);
}
