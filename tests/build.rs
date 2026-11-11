use std::fs;

use adr2skill::{build_dir, to_skill};

const SUPERSEDED_MADR: &str = r#"---
status: superseded by ADR-0005
date: 2026-01-10
---
# Use XML for service payloads

## Context and Problem Statement

Services need a payload format.

## Decision Outcome

Chosen option: "XML", because tooling exists.
"#;

const ACCEPTED_MADR: &str = r#"---
status: accepted
date: 2026-02-01
---
# Use JSON for service payloads

## Context and Problem Statement

Long history nobody needs at coding time.

## Considered Options

* JSON
* XML

## Decision Outcome

Chosen option: "JSON", because every client parses it.

### Consequences

* Good, because payloads are human readable.

## Pros and Cons of the Options

More history.
"#;

#[test]
fn superseded_madr_produces_no_skill() {
    assert_eq!(to_skill(SUPERSEDED_MADR), None);
}

#[test]
fn rejected_or_deprecated_madr_produces_no_skill() {
    for status in ["rejected", "deprecated"] {
        let text = ACCEPTED_MADR.replace("status: accepted", &format!("status: {status}"));
        assert_eq!(to_skill(&text), None, "status {status}");
    }
}

#[test]
fn accepted_madr_keeps_decision_and_drops_history() {
    let skill = to_skill(ACCEPTED_MADR)
        .expect("accepted ADR becomes a skill")
        .markdown;

    assert!(skill.starts_with("---\nname: use-json-for-service-payloads\n"));
    assert!(skill.contains(r#"Chosen option: "JSON""#));
    assert!(skill.contains("payloads are human readable"));
    assert!(!skill.contains("Long history"));
    assert!(!skill.contains("More history"));
}

#[test]
fn long_titles_keep_valid_skill_names_within_limit() {
    for (title, expected) in [
        ("A".repeat(80), "a".repeat(64)),
        (format!("{} More", "A".repeat(63)), "a".repeat(63)),
    ] {
        let text = ACCEPTED_MADR.replace("# Use JSON for service payloads", &format!("# {title}"));
        let skill = to_skill(&text).unwrap();
        assert_eq!(skill.name, expected);
        assert!(
            skill
                .markdown
                .starts_with(&format!("---\nname: {expected}\n"))
        );
    }
}

#[test]
fn description_names_topic_and_choice() {
    let skill = to_skill(ACCEPTED_MADR)
        .expect("accepted ADR becomes a skill")
        .markdown;

    assert!(skill.contains(concat!(
        "\ndescription: \"Apply when work touches use json for service payloads.",
        r#" Team decision: Chosen option: \"JSON\", because every client parses it.""#,
        "\n"
    )));
}

#[test]
fn build_dir_writes_one_skill_folder_per_active_adr() {
    let root = std::env::temp_dir().join(format!("adr2skill-build-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::write(adrs.join("0001-json.md"), ACCEPTED_MADR).unwrap();
    fs::write(adrs.join("0002-xml.md"), SUPERSEDED_MADR).unwrap();

    let written = build_dir(&adrs, &out, None).unwrap();

    assert_eq!(written, vec!["use-json-for-service-payloads".to_string()]);
    let skill = fs::read_to_string(out.join("use-json-for-service-payloads/SKILL.md")).unwrap();
    assert!(skill.contains(r#"Chosen option: "JSON""#));
    assert!(!out.join("use-xml-for-service-payloads").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rebuild_removes_only_untouched_skills_owned_by_same_source() {
    let root = std::env::temp_dir().join(format!("adr2skill-rebuild-{}", std::process::id()));
    let (adrs, other, out) = (root.join("adr"), root.join("other"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::create_dir_all(&other).unwrap();
    let source = adrs.join("0001.md");
    fs::write(&source, ACCEPTED_MADR).unwrap();
    fs::write(other.join("0002.md"), NYGARD).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    build_dir(&other, &out, None).unwrap();
    let original = out.join("use-json-for-service-payloads/SKILL.md");
    let renamed = ACCEPTED_MADR.replace("# Use JSON for service payloads", "# Use JSON");
    fs::write(&source, &renamed).unwrap();
    assert_eq!(build_dir(&adrs, &out, None).unwrap(), vec!["use-json"]);
    assert!(!original.exists());
    assert!(out.join("use-postgresql-for-persistence/SKILL.md").exists());

    let current = out.join("use-json/SKILL.md");
    let edited = format!("{}\nHand edit.\n", fs::read_to_string(&current).unwrap());
    fs::write(&current, &edited).unwrap();
    fs::write(
        &source,
        renamed.replace("status: accepted", "status: superseded"),
    )
    .unwrap();
    assert!(build_dir(&adrs, &out, None).unwrap().is_empty());
    assert_eq!(fs::read_to_string(&current).unwrap(), edited);

    fs::remove_file(&current).unwrap();
    fs::remove_dir(current.parent().unwrap()).unwrap();
    fs::write(&source, &renamed).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    fs::write(
        &source,
        renamed.replace("status: accepted", "status: superseded"),
    )
    .unwrap();
    assert!(build_dir(&adrs, &out, None).unwrap().is_empty());
    assert!(!current.exists());
    fs::write(&source, &renamed).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    fs::remove_file(&source).unwrap();
    assert!(build_dir(&adrs, &out, None).unwrap().is_empty());
    assert!(!current.exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn build_refuses_existing_skill_collisions_before_any_changes() {
    let root = std::env::temp_dir().join(format!("adr2skill-collision-{}", std::process::id()));
    let (adrs, other, out) = (root.join("adr"), root.join("other"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::create_dir_all(&other).unwrap();
    fs::write(adrs.join("0000.md"), NYGARD).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    let stale = out.join("use-postgresql-for-persistence/SKILL.md");
    let stale_bytes = fs::read(&stale).unwrap();
    fs::remove_file(adrs.join("0000.md")).unwrap();
    fs::write(
        adrs.join("0001.md"),
        NYGARD.replace("# 2. Use PostgreSQL for persistence", "# Fresh"),
    )
    .unwrap();
    fs::write(adrs.join("0002.md"), ACCEPTED_MADR).unwrap();
    let target = out.join("use-json-for-service-payloads/SKILL.md");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "Private skill.\n").unwrap();
    assert!(build_dir(&adrs, &out, None).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), "Private skill.\n");
    assert_eq!(fs::read(&stale).unwrap(), stale_bytes);
    assert!(!out.join("fresh").exists());

    fs::remove_dir_all(target.parent().unwrap()).unwrap();
    fs::write(other.join("0001.md"), ACCEPTED_MADR).unwrap();
    build_dir(&other, &out, None).unwrap();
    let other_bytes = fs::read(&target).unwrap();
    assert!(build_dir(&adrs, &out, None).is_err());
    assert_eq!(fs::read(&target).unwrap(), other_bytes);
    assert!(!out.join("fresh").exists());

    fs::remove_dir_all(target.parent().unwrap()).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    let edited = format!("{}\nHand edit.\n", fs::read_to_string(&target).unwrap());
    fs::write(&target, &edited).unwrap();
    assert!(build_dir(&adrs, &out, None).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), edited);
    fs::remove_dir_all(&root).unwrap();
}

#[cfg(unix)]
#[test]
fn output_symlinks_never_redirect_writes_or_cleanup() {
    use std::os::unix::fs::symlink;
    let root = std::env::temp_dir().join(format!("adr2skill-links-{}", std::process::id()));
    let (adrs, out, link) = (root.join("adr"), root.join("skills"), root.join("link"));
    fs::create_dir_all(&adrs).unwrap();
    let source = adrs.join("0001.md");
    fs::write(&source, ACCEPTED_MADR).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    let target = out.join("use-json-for-service-payloads/SKILL.md");
    let original = fs::read(&target).unwrap();
    symlink(&out, &link).unwrap();
    fs::write(&source, SUPERSEDED_MADR).unwrap();
    assert!(build_dir(&adrs, &link, None).is_err());
    assert_eq!(fs::read(&target).unwrap(), original);
    fs::write(&source, ACCEPTED_MADR.replace("JSON", "CSV")).unwrap();
    assert!(build_dir(&adrs, &link, None).is_err());
    assert!(!out.join("use-csv-for-service-payloads").exists());
    fs::remove_file(&link).unwrap();

    let outside = root.join("outside");
    fs::rename(target.parent().unwrap(), &outside).unwrap();
    symlink(&outside, target.parent().unwrap()).unwrap();
    fs::write(&source, ACCEPTED_MADR).unwrap();
    assert!(build_dir(&adrs, &out, None).is_err());
    fs::write(&source, SUPERSEDED_MADR).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    assert_eq!(fs::read(outside.join("SKILL.md")).unwrap(), original);
    fs::remove_file(target.parent().unwrap()).unwrap();
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    symlink(outside.join("SKILL.md"), &target).unwrap();
    fs::write(&source, ACCEPTED_MADR).unwrap();
    assert!(build_dir(&adrs, &out, None).is_err());
    fs::write(&source, SUPERSEDED_MADR).unwrap();
    build_dir(&adrs, &out, None).unwrap();
    assert!(
        fs::symlink_metadata(&target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(outside.join("SKILL.md")).unwrap(), original);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn build_dir_refuses_two_adrs_with_the_same_title_and_writes_nothing() {
    let root = std::env::temp_dir().join(format!("adr2skill-dup-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    fs::write(adrs.join("0001-json.md"), ACCEPTED_MADR).unwrap();
    fs::write(adrs.join("0009-json-again.md"), ACCEPTED_MADR).unwrap();

    let err = build_dir(&adrs, &out, None).unwrap_err().to_string();

    assert!(
        err.contains("0001-json.md") && err.contains("0009-json-again.md"),
        "{err}"
    );
    assert!(!out.exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn build_dir_names_skill_after_file_when_title_has_no_ascii_letters() {
    let root = std::env::temp_dir().join(format!("adr2skill-utf-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    let japanese = ACCEPTED_MADR.replace("# Use JSON for service payloads", "# ログの形式");
    fs::write(adrs.join("0007-Logging.md"), japanese).unwrap();

    let written = build_dir(&adrs, &out, None).unwrap();

    assert_eq!(written, vec!["0007-logging".to_string()]);
    let skill = fs::read_to_string(out.join("0007-logging/SKILL.md")).unwrap();
    assert!(skill.starts_with("---\nname: 0007-logging\n"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn build_dir_never_writes_an_empty_skill_name() {
    let root = std::env::temp_dir().join(format!("adr2skill-empty-{}", std::process::id()));
    let (adrs, out) = (root.join("adr"), root.join("skills"));
    fs::create_dir_all(&adrs).unwrap();
    let japanese = ACCEPTED_MADR.replace("# Use JSON for service payloads", "# ログの形式");
    fs::write(adrs.join("ログ.md"), japanese).unwrap();

    assert_eq!(
        build_dir(&adrs, &out, None).unwrap(),
        vec!["adr".to_string()]
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn status_line_in_body_is_honoured_case_insensitively() {
    let old_madr = "# Use XML\n\n* Status: Superseded by ADR-0004\n* Date: 2019-03-01\n\n## Decision Outcome\n\nChosen option: \"XML\".\n";
    assert_eq!(to_skill(old_madr), None);
}

const NYGARD: &str = "# 2. Use PostgreSQL for persistence

Date: 2024-01-01

## Status

Accepted

## Context

Long history nobody needs at coding time.

## Decision

We will use PostgreSQL for every service database.

## Consequences

Ops must run point in time backups.
";

#[test]
fn superseded_nygard_status_section_produces_no_skill() {
    let text = NYGARD.replace(
        "\nAccepted\n",
        "\nSuperseded by [3. Use CockroachDB](0003-use-cockroachdb.md)\n",
    );
    assert_eq!(to_skill(&text), None);
}

#[test]
fn real_adr_status_controls_emission_across_markdown_forms() {
    let mut cases = Vec::new();
    for status in ["\"superseded\"", "'rejected'", "\"Deprecated\" # old"] {
        cases.push((
            ACCEPTED_MADR.replace("status: accepted", &format!("status: {status}")),
            false,
        ));
    }
    cases.push((
        NYGARD
            .replace("## Status", "## Status   ")
            .replace("\nAccepted\n", "\nSuperseded\n"),
        false,
    ));
    for fence in ["```yaml", "~~~yaml"] {
        let end = &fence[..3];
        let sample = format!("{fence}\nstatus: accepted\n## Status\nAccepted\n{end}\n");
        cases.push((
            NYGARD
                .replace("Date: 2024-01-01", &sample)
                .replace("\nAccepted\n\n## Context", "\nSuperseded\n\n## Context"),
            false,
        ));
        cases.push((
            NYGARD.replace(
                "Long history nobody needs at coding time.",
                &format!("{fence}\nstatus: superseded\n{end}"),
            ),
            true,
        ));
    }
    cases.push((
        NYGARD.replace(
            "Long history nobody needs at coding time.",
            "status: superseded",
        ),
        true,
    ));
    for (text, is_active) in cases {
        assert_eq!(to_skill(&text).is_some(), is_active, "{text}");
    }
}

#[test]
fn accepted_nygard_keeps_decision_and_consequences() {
    let skill = to_skill(NYGARD)
        .expect("accepted Nygard ADR becomes a skill")
        .markdown;

    assert!(
        skill.starts_with("---\nname: use-postgresql-for-persistence\n"),
        "{skill}"
    );
    assert!(skill.contains("Team decision: We will use PostgreSQL for every service database."));
    assert!(skill.contains("## Decision\n\nWe will use PostgreSQL"));
    assert!(skill.contains("## Consequences\n\nOps must run"));
    assert!(!skill.contains("Long history"));
    assert!(!skill.contains("Date: 2024"));
}

const Y_STATEMENT: &str = "# Cache sessions in Redis

In the context of the login service, facing slow session lookups, we decided for Redis and neglected Memcached, to achieve sub millisecond reads, accepting one more service to run.

## Notes

Long history nobody needs at coding time.
";

#[test]
fn y_statement_keeps_only_the_statement() {
    let skill = to_skill(Y_STATEMENT)
        .expect("Y-statement ADR becomes a skill")
        .markdown;

    assert!(
        skill.starts_with("---\nname: cache-sessions-in-redis\n"),
        "{skill}"
    );
    assert!(skill.contains("Team decision: In the context of the login service"));
    assert!(
        skill.ends_with("accepting one more service to run.\n"),
        "{skill}"
    );
    assert!(!skill.contains("Long history"));
}
