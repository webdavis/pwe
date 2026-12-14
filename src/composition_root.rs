#[cfg(test)]
mod tests;

use crate::agent_command::AgentCommand;
use crate::command::{Answer, Commands};
use crate::env_command::EnvCommand;
use crate::rex_command::RexCommand;
use crate::rex_config::EmbeddedRexConfig;
use crate::service_command::ServiceCommand;
use crate::sqlite_fact_store::SQLiteFactStore;
use environment::{
    Clock, CommandEnvironmentClient, CommandRunner, CompositeEnvironmentInspector,
    EnvironmentWatch, ExternalEnvironmentInspector, FactCachePolicy, FallbackEnvironmentInspector,
    FileReader, JournalEnvironmentClient, LocalEnvironmentInspector, Pause,
    SavingEnvironmentInspector, ScopedEnvironmentInspector, Subject, WatchLog,
    git_branch_fact_mapper, git_branch_fact_mapper::GitBranchFactMapper,
    omp_event_fact_mapper::OmpEventFactMapper,
};
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

pub type StartIntervalPause = dyn Fn(Duration) -> Box<dyn Pause>;

pub struct CompositionRoot<'a> {
    pub runner: &'a dyn CommandRunner,
    pub reader: &'a dyn FileReader,
    pub clock: &'a dyn Clock,
    pub log: &'a dyn WatchLog,
    pub interval_pause: &'a StartIntervalPause,
    pub pwe: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub folder: String,
    pub xdg_state_home: Option<OsString>,
}

impl CompositionRoot<'_> {
    pub fn run(&self, arguments: &[String]) -> Answer {
        let runner: &dyn CommandRunner = self.runner;
        let home = self.home.as_deref();
        let rex = RexCommand {
            config: &EmbeddedRexConfig,
            pwe: self.pwe.as_deref(),
        };
        let list = || agent::list(&[], &[], self.clock.now());
        let agents = AgentCommand { list: &list, home };
        let branch_client = CommandEnvironmentClient {
            runner,
            command: git_branch_fact_mapper::COMMAND,
        };
        let branch_mapper = GitBranchFactMapper {
            subject: Subject::Folder {
                path: self.folder.clone(),
            },
        };
        let branch = ExternalEnvironmentInspector {
            client: &branch_client,
            mapper: &branch_mapper,
            clock: self.clock,
        };
        let environment = CompositeEnvironmentInspector {
            inspectors: &[&branch],
        };
        let state = self
            .xdg_state_home
            .as_ref()
            .map(PathBuf::from)
            .or_else(|| home.map(|home| home.join(".local/state")));
        let facts = SQLiteFactStore::at(
            state
                .as_deref()
                .map(|state| state.join("pwe/environment.sqlite")),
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
            clock: self.clock,
        };
        let falling_back = FallbackEnvironmentInspector {
            primary: &saving,
            fallback: &remembered,
        };
        let sessions = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: Subject::is_session,
        };
        let listed = CompositeEnvironmentInspector {
            inspectors: &[&falling_back, &sessions],
        };
        let env = EnvCommand {
            inspector: &listed,
            history: &facts,
        };
        let journals = JournalEnvironmentClient::new(
            self.reader,
            state.as_deref().map(|state| state.join("pwe/journal")),
        );
        let events = OmpEventFactMapper::default();
        let omp = ExternalEnvironmentInspector {
            client: &journals,
            mapper: &events,
            clock: self.clock,
        };
        let reported = CompositeEnvironmentInspector {
            inspectors: &[&omp],
        };
        let recording = SavingEnvironmentInspector {
            inner: &reported,
            store: &facts,
        };
        let pause = (self.interval_pause)(Duration::from_secs(1));
        let watch = EnvironmentWatch {
            inspector: &recording,
            pause: pause.as_ref(),
            log: self.log,
        };
        let service_log = home.map(|home| home.join("Library/Logs/pwe-service.log"));
        let service = ServiceCommand {
            watch: &watch,
            pwe: self.pwe.as_deref(),
            log: service_log.as_deref(),
        };
        Commands {
            nouns: &[&rex, &agents, &env, &service],
        }
        .run(arguments)
    }
}
