mod agent_command;
mod agent_json;
mod agent_view;
mod command;
mod composition_root;
mod env_command;
mod failure_line;
mod file_change_inspection_trigger;
mod interval_inspection_trigger;
mod local_file_reader;
mod printable;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod rex_session_start;
mod service_command;
mod session_listing;
mod sqlite_fact_store;
mod state_folder;
mod stderr_inspection_failure_log;

use composition_root::CompositionRoot;
use file_change_inspection_trigger::FileChangeInspectionTrigger;
use interval_inspection_trigger::IntervalInspectionTrigger;
use local_file_reader::LocalFileReader;
use process_command_runner::ProcessCommandRunner;
use std::process::ExitCode;
use std::time::SystemTime;
use stderr_inspection_failure_log::StderrInspectionFailureLog;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let answer = CompositionRoot {
        runner: &ProcessCommandRunner,
        reader: &LocalFileReader,
        current_time: &SystemTime::now,
        log: &StderrInspectionFailureLog,
        file_change_trigger: &|folder, at_most| {
            Box::new(FileChangeInspectionTrigger::watching(folder, at_most))
        },
        interval_trigger: &|interval| Box::new(IntervalInspectionTrigger { interval }),
        pwe: std::env::current_exe().ok(),
        home: std::env::home_dir(),
        folder: std::env::current_dir()
            .map(|folder| folder.to_string_lossy().into_owned())
            .unwrap_or_default(),
        xdg_state_home: std::env::var_os("XDG_STATE_HOME"),
        rex_block: std::env::var_os("REX_BLOCK"),
        rex_bin_dir: std::env::var_os("REX_BIN_DIR"),
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
