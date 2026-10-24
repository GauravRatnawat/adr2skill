use adr2skill::to_skill;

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
    let skill = to_skill(ACCEPTED_MADR).expect("accepted ADR becomes a skill").markdown;

    assert!(skill.starts_with("---\nname: use-json-for-service-payloads\n"));
    assert!(skill.contains(r#"Chosen option: "JSON""#));
    assert!(skill.contains("payloads are human readable"));
    assert!(!skill.contains("Long history"));
    assert!(!skill.contains("More history"));
}

#[test]
fn description_names_topic_and_choice() {
    let skill = to_skill(ACCEPTED_MADR).expect("accepted ADR becomes a skill").markdown;

    assert!(skill.contains(concat!(
        "\ndescription: \"Apply when work touches use json for service payloads.",
        r#" Team decision: Chosen option: \"JSON\", because every client parses it.""#,
        "\n"
    )));
}
