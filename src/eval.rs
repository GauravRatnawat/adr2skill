//! Measure whether skill descriptions make a model pick the right skill.

#[derive(Debug, PartialEq)]
pub struct Case {
    /// Skill the model should pick, or `None` when no skill applies.
    pub expect: Option<String>,
    pub prompt: String,
}

/// One `expected-skill: prompt` per line; `none:` for prompts that should load no skill.
/// Blank lines and `#` comments are skipped.
pub fn parse_cases(text: &str) -> Result<Vec<Case>, String> {
    text.lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let (expect, prompt) = line
                .split_once(':')
                .ok_or(format!("line {number}: expected `skill-name: prompt`"))?;
            let expect = expect.trim();
            Ok(Case {
                expect: (expect != "none").then(|| expect.to_string()),
                prompt: prompt.trim().to_string(),
            })
        })
        .collect()
}
