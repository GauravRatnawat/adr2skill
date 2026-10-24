use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "usage: adr2skill build <adr-dir> <skills-dir>";

// ponytail: hand-rolled args for one subcommand, switch to clap when a second one lands
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [command, adr_dir, out] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if command != "build" {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match adr2skill::build_dir(Path::new(adr_dir), Path::new(out)) {
        Ok(names) => {
            for name in names {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("adr2skill: {adr_dir}: {err}");
            ExitCode::FAILURE
        }
    }
}
