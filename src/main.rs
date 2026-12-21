mod agent_command;
mod agent_json;
mod agent_view;
mod command;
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
mod state_folder;
mod stderr_inspection_failure_log;
mod time_argument;

use agent_command::AgentCommand;
use command::Commands;
use env_command::EnvCommand;
use environment::{
    CompositeEnvironmentInspector, EnvironmentInspector, ExternalEnvironmentInspector,
    FactCachePolicy, FactStore, FallbackEnvironmentInspector, JournalEnvironmentClient,
    LocalEnvironmentInspector, SQLiteFactStore, ScopedEnvironmentInspector, Subject,
};
use environment_fact_mappers::{
    git_branch_fact_mapper::GitBranchEnvironmentFactMapper,
    github_pull_request_fact_mapper::GitHubPullRequestEnvironmentFactMapper,
    harness_event_fact_mapper::HarnessEventEnvironmentFactMapper,
    machine_load_fact_mapper::MachineLoadEnvironmentFactMapper,
    machine_memory_fact_mapper::MachineMemoryEnvironmentFactMapper,
    machine_storage_fact_mapper::MachineStorageEnvironmentFactMapper,
    machine_swap_fact_mapper::MachineSwapEnvironmentFactMapper,
};
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGathererComposite};
use file_change_inspection_trigger::FileChangeInspectionTrigger;
use interval_inspection_trigger::IntervalInspectionTrigger;
use local_file_reader::LocalFileReader;
use process_command_runner::ProcessCommandRunner;
use rex_command::RexCommand;
use rex_config::EmbeddedRexConfig;
use rex_session_start::RexSessionStart;
use service::EnvironmentMonitor;
use service_command::ServiceCommand;
use session_listing::session_listing;
use state_folder::state_folder;
use std::process::ExitCode;
use std::time::SystemTime;
use stderr_inspection_failure_log::StderrInspectionFailureLog;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let pwe = std::env::current_exe().ok();
    let home = std::env::home_dir();
    let runner = ProcessCommandRunner;
    let (branch_client, branch_mapper) = GitBranchEnvironmentFactMapper::with_client(
        &runner,
        Subject::Folder {
            path: std::env::current_dir()
                .map(|folder| folder.to_string_lossy().into_owned())
                .unwrap_or_default(),
        },
    );
    let branch = ExternalEnvironmentInspector {
        client: &branch_client,
        mapper: &branch_mapper,
        current_time: &SystemTime::now,
    };
    let (memory_client, memory_mapper) = MachineMemoryEnvironmentFactMapper::with_client(&runner);
    let memory = ExternalEnvironmentInspector {
        client: &memory_client,
        mapper: &memory_mapper,
        current_time: &SystemTime::now,
    };
    let (swap_client, swap_mapper) = MachineSwapEnvironmentFactMapper::with_client(&runner);
    let swap = ExternalEnvironmentInspector {
        client: &swap_client,
        mapper: &swap_mapper,
        current_time: &SystemTime::now,
    };
    let (load_client, load_mapper) = MachineLoadEnvironmentFactMapper::with_client(&runner);
    let load = ExternalEnvironmentInspector {
        client: &load_client,
        mapper: &load_mapper,
        current_time: &SystemTime::now,
    };
    let (storage_client, storage_mapper) =
        MachineStorageEnvironmentFactMapper::with_client(&runner);
    let storage = ExternalEnvironmentInspector {
        client: &storage_client,
        mapper: &storage_mapper,
        current_time: &SystemTime::now,
    };
    let environment = CompositeEnvironmentInspector {
        inspectors: &[&branch, &memory, &swap, &load, &storage],
    };
    let state = state_folder(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        home.as_deref(),
    );
    let saved = state
        .as_deref()
        .map(|state| state.join("environment.sqlite"));
    let facts = SQLiteFactStore::at(saved.clone());
    let list = || {
        session_listing(
            FactStore::retrieve(&facts),
            FactCachePolicy::ONE_DAY,
            SystemTime::now(),
        )
    };
    let agents = AgentCommand {
        list: &list,
        home: home.as_deref(),
    };
    let remembered = LocalEnvironmentInspector {
        store: &facts,
        policy: FactCachePolicy::ONE_DAY,
        current_time: &SystemTime::now,
    };
    let saving = || remembered.save(environment.inspect());
    let falling_back = FallbackEnvironmentInspector {
        primary: &saving,
        fallback: &remembered,
    };
    let sessions = ScopedEnvironmentInspector {
        inner: &remembered,
        scope: HarnessEventEnvironmentFactMapper::reports,
    };
    let recent = LocalEnvironmentInspector {
        store: &facts,
        policy: FactCachePolicy::FIVE_MINUTES,
        current_time: &SystemTime::now,
    };
    let pull_requests = ScopedEnvironmentInspector {
        inner: &recent,
        scope: GitHubPullRequestEnvironmentFactMapper::reports,
    };
    let falling_back = EnvironmentInspectorFactGathererAdapter {
        inspector: &falling_back,
    };
    let sessions = EnvironmentInspectorFactGathererAdapter {
        inspector: &sessions,
    };
    let pull_requests = EnvironmentInspectorFactGathererAdapter {
        inspector: &pull_requests,
    };
    let listed = FactGathererComposite {
        gatherers: &[&falling_back, &sessions, &pull_requests],
    };
    let env = EnvCommand {
        gatherer: &listed,
        history: &remembered,
        current_time: &SystemTime::now,
    };
    let reader = LocalFileReader;
    let record_harnesses = || {
        let facts = SQLiteFactStore::at(saved.clone());
        let journal = state.as_deref().map(|state| state.join("journal"));
        let journal_changed = FileChangeInspectionTrigger::watching(
            journal.as_deref(),
            FileChangeInspectionTrigger::AT_MOST_A_SECOND,
        );
        let journals = JournalEnvironmentClient::new(&reader, journal);
        let events = HarnessEventEnvironmentFactMapper::default();
        let harnesses = ExternalEnvironmentInspector {
            client: &journals,
            mapper: &events,
            current_time: &SystemTime::now,
        };
        let reported = CompositeEnvironmentInspector {
            inspectors: &[&harnesses],
        };
        let remembered = LocalEnvironmentInspector {
            store: &facts,
            policy: FactCachePolicy::ONE_DAY,
            current_time: &SystemTime::now,
        };
        let recording = || remembered.save(reported.inspect());
        EnvironmentMonitor {
            gatherer: &EnvironmentInspectorFactGathererAdapter {
                inspector: &recording,
            },
            trigger: &journal_changed,
            log: &StderrInspectionFailureLog,
        }
        .run();
    };
    let record_github = || {
        let facts = SQLiteFactStore::at(saved.clone());
        let (github_client, github_mapper) =
            GitHubPullRequestEnvironmentFactMapper::with_client(&runner);
        let github = ExternalEnvironmentInspector {
            client: &github_client,
            mapper: &github_mapper,
            current_time: &SystemTime::now,
        };
        let recent = LocalEnvironmentInspector {
            store: &facts,
            policy: FactCachePolicy::FIVE_MINUTES,
            current_time: &SystemTime::now,
        };
        let recording = || recent.save(github.inspect());
        EnvironmentMonitor {
            gatherer: &EnvironmentInspectorFactGathererAdapter {
                inspector: &recording,
            },
            trigger: &IntervalInspectionTrigger::EVERY_FIFTEEN_SECONDS,
            log: &StderrInspectionFailureLog,
        }
        .run();
    };
    let service_log = home
        .as_deref()
        .map(|home| home.join("Library/Logs/pwe-service.log"));
    let service = ServiceCommand {
        jobs: &[&record_harnesses, &record_github],
        pwe: pwe.as_deref(),
        log: service_log.as_deref(),
    };
    let rex_block = std::env::var_os("REX_BLOCK");
    let rex_bin_dir = std::env::var_os("REX_BIN_DIR");
    let session_start = RexSessionStart {
        runner: &runner,
        block: rex_block.as_deref(),
        bin_dir: rex_bin_dir.as_deref(),
    };
    let session_start = |agent: &str| session_start.text(agent);
    let rex = RexCommand {
        config: &EmbeddedRexConfig,
        pwe: pwe.as_deref(),
        session_start: &session_start,
    };
    let answer = Commands {
        nouns: &[&rex, &agents, &env, &service],
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
