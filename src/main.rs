mod age;
mod agent_command;
mod agent_json;
mod agent_view;
mod app_kit_clipboard_reader;
mod clipboard_command;
mod command;
mod composition_root;
mod env_command;
mod fact_gatherer_refresh_warning_decorator;
mod fact_gatherer_service_warning_decorator;
mod fact_gatherer_without_ended_sessions_decorator;
mod failure_line;
mod fallback_trigger_starter;
mod file_change_trigger;
mod history_flags;
mod installed;
mod interval_trigger;
mod local_file_reader;
mod omp_usage_fact_gatherer;
mod printable;
#[cfg(test)]
mod private_pasteboard;
mod process_command_conversation;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod rex_session_start;
mod service_command;
mod service_state_fact_gatherer;
mod service_warning_view;
mod session_journal_fact_gatherer;
mod session_process_fact_gatherer;
mod shown_folder;
mod state_detail;
mod state_folder;
mod statusbar;
mod statusbar_command;
mod statusbar_detail_view;
mod statusbar_view;
mod stderr_failure_log;
mod time_argument;

use app_kit_clipboard_reader::AppKitClipboardReader;
use composition_root::CompositionRoot;
use file_change_trigger::FileChangeTrigger;
use interval_trigger::IntervalTrigger;
use local_file_reader::LocalFileReader;
use process_command_conversation::ProcessCommandConversation;
use process_command_runner::ProcessCommandRunner;
use std::process::ExitCode;
use std::time::SystemTime;
use stderr_failure_log::StderrFailureLog;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let answer = CompositionRoot {
        runner: &ProcessCommandRunner,
        conversation: &ProcessCommandConversation,
        reader: &LocalFileReader,
        clipboard: &AppKitClipboardReader,
        current_time: &SystemTime::now,
        log: &StderrFailureLog,
        file_change_trigger: &|folder| Ok(Box::new(FileChangeTrigger::watching(folder)?)),
        interval_trigger: &|interval| Box::new(IntervalTrigger { interval }),
        pwe: std::env::current_exe(),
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
