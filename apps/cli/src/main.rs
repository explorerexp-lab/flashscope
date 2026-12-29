use std::{env, process::ExitCode};

const USAGE: &str = "Usage: flashscope-cli --version | --help";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some(arg), None) if arg == "--version" => {
            println!("flashscope-cli {}", flashscope_core::VERSION);
        }
        (Some(arg), None) if arg == "--help" => println!("{USAGE}"),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
