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

#[test]
fn superseded_madr_produces_no_skill() {
    assert_eq!(to_skill(SUPERSEDED_MADR), None);
}
