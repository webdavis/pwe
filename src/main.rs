mod agent_command;
mod agent_view;
mod command;
mod env_command;
mod failure_line;
mod interval_pause;
mod local_file_reader;
mod printable;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod service_command;
mod sqlite_fact_store;
mod state_folder;
mod stderr_watch_log;
mod system_clock;

use agent_command::AgentCommand;
use command::Commands;
use env_command::EnvCommand;
use environment::{
    CommandEnvironmentClient, CompositeEnvironmentInspector, EnvironmentWatch,
    ExternalEnvironmentInspector, FactCachePolicy, FallbackEnvironmentInspector,
    JournalEnvironmentClient, LocalEnvironmentInspector, SavingEnvironmentInspector,
    ScopedEnvironmentInspector, Subject,
};
use environment_queries::{
    git_branch_fact_mapper, git_branch_fact_mapper::GitBranchEnvironmentFactMapper,
    harness_event_fact_mapper::HarnessEventEnvironmentFactMapper, machine_load_fact_mapper,
    machine_load_fact_mapper::MachineLoadEnvironmentFactMapper, machine_memory_fact_mapper,
    machine_memory_fact_mapper::MachineMemoryEnvironmentFactMapper, machine_storage_fact_mapper,
    machine_storage_fact_mapper::MachineStorageEnvironmentFactMapper, machine_swap_fact_mapper,
    machine_swap_fact_mapper::MachineSwapEnvironmentFactMapper,
};
use interval_pause::IntervalPause;
use local_file_reader::LocalFileReader;
use process_command_runner::ProcessCommandRunner;
use rex_command::RexCommand;
use rex_config::EmbeddedRexConfig;
use service_command::ServiceCommand;
use sqlite_fact_store::SQLiteFactStore;
use state_folder::state_folder;
use std::process::ExitCode;
use std::time::SystemTime;
use stderr_watch_log::StderrWatchLog;
use system_clock::SystemClock;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let pwe = std::env::current_exe().ok();
    let home = std::env::home_dir();
    let rex = RexCommand {
        config: &EmbeddedRexConfig,
        pwe: pwe.as_deref(),
    };
    let list = || agent::list(&[], &[], SystemTime::now());
    let agents = AgentCommand {
        list: &list,
        home: home.as_deref(),
    };
    let runner = ProcessCommandRunner;
    let clock = SystemClock;
    let branch_client = CommandEnvironmentClient {
        runner: &runner,
        command: git_branch_fact_mapper::COMMAND,
    };
    let branch_mapper = GitBranchEnvironmentFactMapper {
        subject: Subject::Folder {
            path: std::env::current_dir()
                .map(|folder| folder.to_string_lossy().into_owned())
                .unwrap_or_default(),
        },
    };
    let branch = ExternalEnvironmentInspector {
        client: &branch_client,
        mapper: &branch_mapper,
        clock: &clock,
    };
    let memory_client = CommandEnvironmentClient {
        runner: &runner,
        command: machine_memory_fact_mapper::COMMAND,
    };
    let memory = ExternalEnvironmentInspector {
        client: &memory_client,
        mapper: &MachineMemoryEnvironmentFactMapper,
        clock: &clock,
    };
    let swap_client = CommandEnvironmentClient {
        runner: &runner,
        command: machine_swap_fact_mapper::COMMAND,
    };
    let swap = ExternalEnvironmentInspector {
        client: &swap_client,
        mapper: &MachineSwapEnvironmentFactMapper,
        clock: &clock,
    };
    let load_client = CommandEnvironmentClient {
        runner: &runner,
        command: machine_load_fact_mapper::COMMAND,
    };
    let load = ExternalEnvironmentInspector {
        client: &load_client,
        mapper: &MachineLoadEnvironmentFactMapper,
        clock: &clock,
    };
    let storage_client = CommandEnvironmentClient {
        runner: &runner,
        command: machine_storage_fact_mapper::COMMAND,
    };
    let storage = ExternalEnvironmentInspector {
        client: &storage_client,
        mapper: &MachineStorageEnvironmentFactMapper,
        clock: &clock,
    };
    let environment = CompositeEnvironmentInspector {
        inspectors: &[&branch, &memory, &swap, &load, &storage],
    };
    let state = state_folder(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        home.as_deref(),
    );
    let facts = SQLiteFactStore::at(
        state
            .as_deref()
            .map(|state| state.join("environment.sqlite")),
    );
    let saving = SavingEnvironmentInspector {
        inner: &environment,
        store: &facts,
    };
    let remembered = LocalEnvironmentInspector {
        store: &facts,
        policy: FactCachePolicy::ONE_DAY,
        clock: &clock,
    };
    let falling_back = FallbackEnvironmentInspector {
        primary: &saving,
        fallback: &remembered,
    };
    let sessions = ScopedEnvironmentInspector {
        inner: &remembered,
        scope: Subject::is_reported,
    };
    let listed = CompositeEnvironmentInspector {
        inspectors: &[&falling_back, &sessions],
    };
    let env = EnvCommand {
        inspector: &listed,
        history: &facts,
    };
    let reader = LocalFileReader;
    let journals =
        JournalEnvironmentClient::new(&reader, state.as_deref().map(|state| state.join("journal")));
    let events = HarnessEventEnvironmentFactMapper::default();
    let harnesses = ExternalEnvironmentInspector {
        client: &journals,
        mapper: &events,
        clock: &clock,
    };
    let reported = CompositeEnvironmentInspector {
        inspectors: &[&harnesses],
    };
    let recording = SavingEnvironmentInspector {
        inner: &reported,
        store: &facts,
    };
    let pause = IntervalPause::EVERY_SECOND;
    let watch = EnvironmentWatch {
        inspector: &recording,
        pause: &pause,
        log: &StderrWatchLog,
    };
    let service_log = home
        .as_deref()
        .map(|home| home.join("Library/Logs/pwe-service.log"));
    let service = ServiceCommand {
        watch: &watch,
        pwe: pwe.as_deref(),
        log: service_log.as_deref(),
    };
    let answer = Commands {
        nouns: &[&rex, &agents, &env, &service],
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
