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
