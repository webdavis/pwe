mod agent_command;
mod agent_json;
mod agent_view;
mod command;
mod composition_root;
mod env_command;
mod failure_line;
mod fallback_trigger_starter;
mod file_change_trigger;
mod history_flags;
mod interval_trigger;
mod local_file_reader;
mod printable;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod rex_session_start;
mod service_command;
mod service_state_fact_gatherer;
mod service_warning_fact_gatherer;
mod session_journal_fact_gatherer;
mod session_process_fact_gatherer;
mod state_folder;
mod statusbar {
    pub mod badge;
    pub mod colours;
    pub mod counts;
    pub mod machine;
    pub mod meter;
    pub mod pieces;
    #[cfg(test)]
    pub mod plain;
    pub mod provider;
    pub mod states;
}
mod stderr_failure_log;
mod time_argument;

use composition_root::CompositionRoot;
use file_change_trigger::FileChangeTrigger;
use interval_trigger::IntervalTrigger;
use local_file_reader::LocalFileReader;
use process_command_runner::ProcessCommandRunner;
use std::process::ExitCode;
use std::time::SystemTime;
use stderr_failure_log::StderrFailureLog;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let answer = CompositionRoot {
        runner: &ProcessCommandRunner,
        reader: &LocalFileReader,
        current_time: &SystemTime::now,
        log: &StderrFailureLog,
        file_change_trigger: &|folder| Ok(Box::new(FileChangeTrigger::watching(folder)?)),
        interval_trigger: &|interval| Box::new(IntervalTrigger { interval }),
        pwe: std::env::current_exe().ok(),
        home: std::env::home_dir(),
        folder: std::env::current_dir()
            .map(|folder| folder.to_string_lossy().into_owned())
            .unwrap_or_default(),
        xdg_state_home: std::env::var_os("XDG_STATE_HOME"),
        rex_block: std::env::var_os("REX_BLOCK"),
        rex_bin_dir: std::env::var_os("REX_BIN_DIR"),
        process_id: std::process::id(),
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
