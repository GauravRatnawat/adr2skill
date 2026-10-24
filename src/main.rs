use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

use adr2skill::eval;

const USAGE: &str = "usage:
  adr2skill build <adr-dir> <skills-dir> [--source <name>]
  adr2skill check <adr-dir> <skills-dir> [--source <name>]
  adr2skill eval <skills-dir> <cases-file> [--ask \"<model command>\"]   (default: claude -p)";
const DEFAULT_ASK: &str = "claude -p";

// ponytail: hand-rolled args via slice patterns, switch to clap when flags pile up
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["build", adr_dir, out] => build(adr_dir, out, None),
        ["build", adr_dir, out, "--source", source] => build(adr_dir, out, Some(source)),
        ["check", adr_dir, out] => check(adr_dir, out, None),
        ["check", adr_dir, out, "--source", source] => check(adr_dir, out, Some(source)),
        ["eval", skills, cases] => run_eval(skills, cases, DEFAULT_ASK),
        ["eval", skills, cases, "--ask", ask] => run_eval(skills, cases, ask),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn build(adr_dir: &str, out: &str, source: Option<&str>) -> ExitCode {
    match adr2skill::build_dir_with_source(Path::new(adr_dir), Path::new(out), source) {
        Ok(names) => {
            for name in names {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => fail(adr_dir, err),
    }
}

fn check(adr_dir: &str, out: &str, source: Option<&str>) -> ExitCode {
    match adr2skill::check_dir_with_source(Path::new(adr_dir), Path::new(out), source) {
        Ok(drift) if drift.is_empty() => {
            println!("Skills current.");
            ExitCode::SUCCESS
        }
        Ok(drift) => {
            for row in drift {
                println!("{row}");
            }
            ExitCode::FAILURE
        }
        Err(err) => fail(adr_dir, err),
    }
}

fn run_eval(skills_dir: &str, cases_file: &str, ask: &str) -> ExitCode {
    let skills = match eval::read_skills(Path::new(skills_dir)) {
        Ok(skills) => skills,
        Err(err) => return fail(skills_dir, err),
    };
    let cases = match fs::read_to_string(cases_file).map(|text| eval::parse_cases(&text)) {
        Ok(Ok(cases)) => cases,
        Ok(Err(err)) => return fail(cases_file, err),
        Err(err) => return fail(cases_file, err),
    };
    let report = match eval::evaluate(&skills, &cases, |prompt| ask_model(ask, prompt)) {
        Ok(report) => report,
        Err(err) => return fail(ask, err),
    };
    for miss in &report.misses {
        println!("MISS {miss}");
    }
    println!("{}/{} passed", report.passed, report.total);
    if report.passed == report.total {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Parse quotes, run program directly. Feed prompt on stdin, read reply from stdout.
fn ask_model(ask: &str, prompt: &str) -> io::Result<String> {
    let parts = shlex::split(ask).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "bad quotes in --ask command")
    })?;
    let (program, args) = parts
        .split_first()
        .filter(|(program, _)| !program.is_empty())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty --ask command"))?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("stdin piped");
    let prompt = prompt.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(prompt.as_bytes()));
    let output = child.wait_with_output();
    let sent = writer
        .join()
        .map_err(|_| io::Error::other("prompt writer failed"))?;
    let output = output?;
    sent?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn fail(context: &str, err: impl std::fmt::Display) -> ExitCode {
    eprintln!("adr2skill: {context}: {err}");
    ExitCode::FAILURE
}
