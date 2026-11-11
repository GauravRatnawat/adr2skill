use std::{fs, path::PathBuf};

use adr2skill::{build_dir, check_dir};

fn dirs(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("adr2skill-group-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let adrs = root.join("adrs");
    fs::create_dir_all(&adrs).unwrap();
    let out = root.join("skills");
    (root, adrs, out)
}

fn adr(tags: &str, title: &str, decision: &str) -> String {
    format!("---\nstatus: accepted\n{tags}---\n# {title}\n\n## Decision\n\n{decision}\n")
}

#[test]
fn adrs_sharing_tag_become_one_skill() {
    let (root, adrs, out) = dirs("shared");
    fs::write(
        adrs.join("0001-topics.md"),
        adr(
            "tags: [kafka]\n",
            "Name Kafka topics by domain",
            "Prefix topics with domain.",
        ),
    )
    .unwrap();
    fs::write(
        adrs.join("0002-retention.md"),
        adr(
            "tags: [kafka]\n",
            "Keep Kafka events seven days",
            "Set retention to seven days.",
        ),
    )
    .unwrap();

    let names = build_dir(&adrs, &out, None).unwrap();

    assert_eq!(names, vec!["kafka".to_string()]);
    let skill = fs::read_to_string(out.join("kafka/SKILL.md")).unwrap();
    assert!(skill.contains("Prefix topics with domain."));
    assert!(skill.contains("Set retention to seven days."));
    assert!(skill.contains("adr2skill-source: \"0001-topics.md, 0002-retention.md\""));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn untagged_adr_keeps_own_skill_next_to_group() {
    let (root, adrs, out) = dirs("untagged");
    fs::write(
        adrs.join("0001.md"),
        adr("tags:\n  - Kafka\n", "Topics", "Prefix."),
    )
    .unwrap();
    fs::write(adrs.join("0002.md"), adr("", "Use JSON logs", "Log JSON.")).unwrap();

    let names = build_dir(&adrs, &out, None).unwrap();

    assert_eq!(
        names,
        vec!["use-json-logs".to_string(), "kafka".to_string()]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn adr_with_two_tags_joins_both_groups() {
    let (root, adrs, out) = dirs("two");
    fs::write(
        adrs.join("0001.md"),
        adr("tags: kafka, logging\n", "Log events", "Log each event."),
    )
    .unwrap();

    build_dir(&adrs, &out, None).unwrap();

    for tag in ["kafka", "logging"] {
        let skill = fs::read_to_string(out.join(tag).join("SKILL.md")).unwrap();
        assert!(skill.contains("Log each event."), "{tag}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn check_flags_group_stale_when_one_member_changes() {
    let (root, adrs, out) = dirs("stale");
    fs::write(
        adrs.join("0001.md"),
        adr("tags: [kafka]\n", "Topics", "Prefix."),
    )
    .unwrap();
    fs::write(
        adrs.join("0002.md"),
        adr("tags: [kafka]\n", "Retention", "Seven days."),
    )
    .unwrap();
    build_dir(&adrs, &out, None).unwrap();
    assert!(check_dir(&adrs, &out, None).unwrap().is_empty());

    fs::write(
        adrs.join("0002.md"),
        adr("tags: [kafka]\n", "Retention", "Three days."),
    )
    .unwrap();

    assert_eq!(
        check_dir(&adrs, &out, None).unwrap(),
        vec!["stale kafka".to_string()]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_removed_when_all_members_retire() {
    let (root, adrs, out) = dirs("retire");
    fs::write(
        adrs.join("0001.md"),
        adr("tags: [kafka]\n", "Topics", "Prefix."),
    )
    .unwrap();
    build_dir(&adrs, &out, None).unwrap();

    fs::write(
        adrs.join("0001.md"),
        "---\nstatus: superseded\ntags: [kafka]\n---\n# Topics\n\n## Decision\n\nPrefix.\n",
    )
    .unwrap();
    build_dir(&adrs, &out, None).unwrap();

    assert!(!out.join("kafka").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tag_clashing_with_untagged_skill_fails_before_writes() {
    let (root, adrs, out) = dirs("clash");
    fs::write(
        adrs.join("0001.md"),
        adr("tags: [kafka]\n", "Topics", "Prefix."),
    )
    .unwrap();
    fs::write(adrs.join("0002.md"), adr("", "Kafka", "Use Kafka.")).unwrap();

    let err = build_dir(&adrs, &out, None).unwrap_err();

    assert!(
        err.to_string().contains("both become skill `kafka`"),
        "{err}"
    );
    assert!(!out.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fallback_body_keeps_single_title_in_group() {
    let (root, adrs, out) = dirs("fallback");
    fs::write(
        adrs.join("0001.md"),
        "---\ntags: [kafka]\n---\n# Kafka notes\n\nUse Kafka.\n",
    )
    .unwrap();

    build_dir(&adrs, &out, None).unwrap();

    let skill = fs::read_to_string(out.join("kafka/SKILL.md")).unwrap();
    assert_eq!(skill.matches("# Kafka notes").count(), 1, "{skill}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn yaml_comment_after_tag_is_not_part_of_tag() {
    let (root, adrs, out) = dirs("comment");
    fs::write(
        adrs.join("0001.md"),
        adr("tags: kafka # infra\n", "Topics", "Prefix."),
    )
    .unwrap();
    fs::write(
        adrs.join("0002.md"),
        adr("tags:\n  - kafka # infra\n", "Retention", "Seven days."),
    )
    .unwrap();

    assert_eq!(
        build_dir(&adrs, &out, None).unwrap(),
        vec!["kafka".to_string()]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tagged_adr_with_comma_in_filename_fails_before_writes() {
    let (root, adrs, out) = dirs("comma");
    fs::write(
        adrs.join("0001-a, b.md"),
        adr("tags: [kafka]\n", "Topics", "Prefix."),
    )
    .unwrap();

    let err = build_dir(&adrs, &out, None).unwrap_err();

    assert!(err.to_string().contains("comma"), "{err}");
    assert!(!out.exists());
    fs::remove_dir_all(root).unwrap();
}
