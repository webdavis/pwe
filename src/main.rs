mod agent_command;
mod agent_view;
mod command;
mod composition_root;
mod env_command;
mod failure_line;
mod printable;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod sqlite_fact_store;
mod system_clock;

use composition_root::CompositionRoot;
use process_command_runner::ProcessCommandRunner;
use std::process::ExitCode;
use system_clock::SystemClock;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let answer = CompositionRoot {
        runner: &ProcessCommandRunner,
        clock: &SystemClock,
        pwe: std::env::current_exe().ok(),
        home: std::env::home_dir(),
        folder: std::env::current_dir()
            .map(|folder| folder.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
