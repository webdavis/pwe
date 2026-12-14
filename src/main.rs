mod agent_command;
mod agent_view;
mod command;
mod env_command;
mod failure_line;
mod interval_pause;
mod printable;
mod process_command_runner;
mod rex_command;
mod rex_config;
mod service_command;
mod sqlite_fact_store;
mod stderr_watch_log;
mod system_clock;

use agent_command::AgentCommand;
use command::Commands;
use env_command::EnvCommand;
use environment::{
    CommandEnvironmentClient, CompositeEnvironmentInspector, EnvironmentWatch,
    ExternalEnvironmentInspector, FactCachePolicy, FallbackEnvironmentInspector,
    LocalEnvironmentInspector, SavingEnvironmentInspector, Subject, git_branch_fact_mapper,
    git_branch_fact_mapper::GitBranchFactMapper,
};
use interval_pause::IntervalPause;
use process_command_runner::ProcessCommandRunner;
use rex_command::RexCommand;
use rex_config::EmbeddedRexConfig;
use service_command::ServiceCommand;
use sqlite_fact_store::SQLiteFactStore;
use std::process::ExitCode;
use std::time::{Duration, SystemTime};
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
    let branch_mapper = GitBranchFactMapper {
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
    let environment = CompositeEnvironmentInspector {
        inspectors: &[&branch],
    };
    let facts = SQLiteFactStore::at(
        home.as_deref()
            .map(|home| home.join(".local/state/pwe/environment.sqlite")),
    );
    let saving = SavingEnvironmentInspector {
        inner: &environment,
        store: &facts,
    };
    let remembered = LocalEnvironmentInspector {
        store: &facts,
        policy: FactCachePolicy {
            max_age: Duration::from_secs(24 * 60 * 60),
        },
        clock: &clock,
    };
    let falling_back = FallbackEnvironmentInspector {
        primary: &saving,
        fallback: &remembered,
    };
    let env = EnvCommand {
        inspector: &falling_back,
        history: &facts,
    };
    let reported = CompositeEnvironmentInspector { inspectors: &[] };
    let recording = SavingEnvironmentInspector {
        inner: &reported,
        store: &facts,
    };
    let pause = IntervalPause {
        interval: Duration::from_secs(1),
    };
    let watch = EnvironmentWatch {
        inspector: &recording,
        pause: &pause,
        log: &StderrWatchLog,
    };
    let service = ServiceCommand { watch: &watch };
    let answer = Commands {
        nouns: &[&rex, &agents, &env, &service],
    }
    .run(&arguments);
    print!("{}", answer.output);
    eprint!("{}", answer.error);
    ExitCode::from(answer.exit_code)
}
