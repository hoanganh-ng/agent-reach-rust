mod channels;

use std::process::ExitCode;

const HELP: &str = "Agent Reach (Rust)\n\nUsage: agent-reach channels\n\n  channels  List supported channels and actions as JSON";

fn main() -> ExitCode {
    let command = std::env::args_os()
        .skip(1)
        .find(|arg| arg != "-v" && arg != "--verbose");
    match command.as_deref() {
        None => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some(command) if ["help", "-h", "--help"].iter().any(|arg| command == *arg) => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some(command) if command == "channels" => match channels::print() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("agent-reach: {error}");
                ExitCode::FAILURE
            }
        },
        Some(command) => {
            eprintln!("agent-reach: command {command:?} is unavailable. Run `agent-reach help`.");
            ExitCode::FAILURE
        }
    }
}
