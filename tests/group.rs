use std::fs;

use adr2skill::build_dir;

#[test]
fn adrs_sharing_tag_become_one_skill() {
    let root = std::env::temp_dir().join(format!("adr2skill-group-{}", std::process::id()));
    let adrs = root.join("adrs");
    let out = root.join("skills");
    fs::create_dir_all(&adrs).unwrap();
    fs::write(
        adrs.join("0001-topics.md"),
        "---\nstatus: accepted\ntags: [kafka]\n---\n# Name Kafka topics by domain\n\n## Decision\n\nPrefix topics with domain.\n",
    )
    .unwrap();
    fs::write(
        adrs.join("0002-retention.md"),
        "---\nstatus: accepted\ntags: [kafka]\n---\n# Keep Kafka events seven days\n\n## Decision\n\nSet retention to seven days.\n",
    )
    .unwrap();

    let names = build_dir(&adrs, &out).unwrap();

    assert_eq!(names, vec!["kafka".to_string()]);
    let skill = fs::read_to_string(out.join("kafka/SKILL.md")).unwrap();
    assert!(skill.contains("Prefix topics with domain."));
    assert!(skill.contains("Set retention to seven days."));
    fs::remove_dir_all(root).unwrap();
}
