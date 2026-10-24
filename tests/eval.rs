use adr2skill::eval::{Case, parse_cases};

#[test]
fn parse_cases_reads_expected_skill_and_prompt_per_line() {
    let text =
        "# comment\n\nuse-postgresql: add a table for invoices\nnone: fix a typo in the README\n";

    let cases = parse_cases(text).unwrap();

    assert_eq!(
        cases,
        vec![
            Case {
                expect: Some("use-postgresql".into()),
                prompt: "add a table for invoices".into()
            },
            Case {
                expect: None,
                prompt: "fix a typo in the README".into()
            },
        ]
    );
}

#[test]
fn evaluate_scores_each_answer_and_lists_misses() {
    use adr2skill::eval::evaluate;

    let skills = vec![(
        "use-postgresql".to_string(),
        "\"Apply when work touches databases.\"".to_string(),
    )];
    let cases =
        parse_cases("use-postgresql: add an invoices table\nnone: fix a README typo\n").unwrap();
    let mut seen = Vec::new();

    let report = evaluate(&skills, &cases, |prompt: &str| {
        seen.push(prompt.to_string());
        Ok(if prompt.contains("invoices") {
            "`use-postgresql`\n"
        } else {
            "use-postgresql"
        }
        .to_string())
    })
    .unwrap();

    assert_eq!((report.passed, report.total), (1, 2));
    assert_eq!(
        report.misses,
        vec!["expected none, got use-postgresql: fix a README typo".to_string()]
    );
    assert!(seen[0].contains("use-postgresql: \"Apply when work touches databases.\""));
}

#[test]
fn evaluate_finds_skill_name_inside_a_chatty_reply() {
    use adr2skill::eval::evaluate;

    let skills = vec![("use-postgresql".to_string(), "\"db\"".to_string())];
    let cases = parse_cases("use-postgresql: add an invoices table\n").unwrap();

    let report = evaluate(&skills, &cases, |_: &str| {
        Ok("I would load **use-postgresql** because it covers databases.".to_string())
    })
    .unwrap();

    assert_eq!(report.passed, 1, "{:?}", report.misses);
}
