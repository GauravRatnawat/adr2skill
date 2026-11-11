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

    assert_eq!((report.passed, report.misses.len()), (1, 1));
    assert_eq!(
        report.misses,
        vec!["expected none, got use-postgresql: fix a README typo".to_string()]
    );
    assert!(seen[0].contains("use-postgresql: \"Apply when work touches databases.\""));
}

#[test]
fn evaluate_rejects_replies_that_do_not_name_one_exact_choice() {
    use adr2skill::eval::evaluate;

    let skills = vec![("use-postgresql".to_string(), "\"db\"".to_string())];
    let cases = parse_cases("none: fix spelling\n").unwrap();

    for reply in [
        "",
        "unknown-skill",
        "API error",
        "Do not load use-postgresql",
        "none or use-postgresql",
    ] {
        let result = evaluate(&skills, &cases, |_| Ok(reply.to_string()));
        assert!(result.is_err(), "bad reply accepted: {reply:?}");
    }
}

#[test]
fn eval_rejects_empty_cases_and_unknown_expected_skills_before_model_calls() {
    use adr2skill::eval::evaluate;
    let skills = vec![("logs".into(), "logs".into())];
    for cases in [
        vec![],
        vec![Case {
            expect: Some("typo".into()),
            prompt: "add log".into(),
        }],
    ] {
        let result = evaluate(&skills, &cases, |_| panic!("bad cases must fail first"));
        assert!(result.is_err());
    }
    for text in ["", "# no cases", ": task", "logs:"] {
        assert!(parse_cases(text).is_err(), "bad input: {text:?}");
    }
}

#[test]
fn read_skills_rejects_empty_or_broken_catalogue() {
    use adr2skill::eval::read_skills;
    use std::fs;
    let root = std::env::temp_dir().join(format!("adr2skill-bad-catalogue-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    assert!(read_skills(&root).is_err());
    fs::create_dir_all(root.join("logs")).unwrap();
    for text in [
        "not frontmatter",
        "---\nname: logs\n---\n",
        "---\nname: logs\ndescription: \n---\n",
    ] {
        fs::write(root.join("logs/SKILL.md"), text).unwrap();
        assert!(read_skills(&root).is_err(), "bad skill accepted: {text:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn read_skills_lists_name_and_description_of_each_skill_folder() {
    use adr2skill::eval::read_skills;
    use std::fs;

    let root = std::env::temp_dir().join(format!("adr2skill-read-{}", std::process::id()));
    fs::create_dir_all(root.join("b-skill")).unwrap();
    fs::create_dir_all(root.join("a-skill")).unwrap();
    fs::create_dir_all(root.join("not-a-skill")).unwrap();
    fs::write(
        root.join("b-skill/SKILL.md"),
        "---\nname: b-skill\ndescription: \"Quoted: yes\"\n---\nbody\n",
    )
    .unwrap();
    fs::write(
        root.join("a-skill/SKILL.md"),
        "---\nname: a-skill\ndescription: plain words\n---\nbody\n",
    )
    .unwrap();

    let skills = read_skills(&root).unwrap();

    assert_eq!(
        skills,
        vec![
            ("a-skill".to_string(), "plain words".to_string()),
            ("b-skill".to_string(), "\"Quoted: yes\"".to_string()),
        ]
    );
    fs::remove_dir_all(&root).unwrap();
}
