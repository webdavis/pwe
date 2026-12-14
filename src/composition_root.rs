#[cfg(test)]
mod tests;

use crate::agent_command::AgentCommand;
use crate::command::{Answer, Commands};
use crate::env_command::EnvCommand;
use crate::rex_command::RexCommand;
use crate::rex_config::EmbeddedRexConfig;
use crate::service_command::ServiceCommand;
use crate::sqlite_fact_store::SQLiteFactStore;
use crate::state_folder::state_folder;
use environment::{
    Clock, CommandEnvironmentClient, CommandRunner, CompositeEnvironmentInspector,
    EnvironmentWatch, ExternalEnvironmentInspector, FactCachePolicy, FallbackEnvironmentInspector,
    FileReader, JournalEnvironmentClient, LocalEnvironmentInspector, Pause,
    SavingEnvironmentInspector, ScopedEnvironmentInspector, Subject, WatchLog,
};
use environment_queries::{
    git_branch_fact_mapper, git_branch_fact_mapper::GitBranchEnvironmentFactMapper,
    harness_event_fact_mapper::HarnessEventEnvironmentFactMapper, machine_load_fact_mapper,
    machine_load_fact_mapper::MachineLoadEnvironmentFactMapper, machine_memory_fact_mapper,
    machine_memory_fact_mapper::MachineMemoryEnvironmentFactMapper, machine_storage_fact_mapper,
    machine_storage_fact_mapper::MachineStorageEnvironmentFactMapper, machine_swap_fact_mapper,
    machine_swap_fact_mapper::MachineSwapEnvironmentFactMapper,
};
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

const JOURNALS_READ_EVERY: Duration = Duration::from_secs(1);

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
        let branch_mapper = GitBranchEnvironmentFactMapper {
            subject: Subject::Folder {
                path: self.folder.clone(),
            },
        };
        let branch = ExternalEnvironmentInspector {
            client: &branch_client,
            mapper: &branch_mapper,
            clock: self.clock,
        };
        let memory_client = CommandEnvironmentClient {
            runner,
            command: machine_memory_fact_mapper::COMMAND,
        };
        let memory = ExternalEnvironmentInspector {
            client: &memory_client,
            mapper: &MachineMemoryEnvironmentFactMapper,
            clock: self.clock,
        };
        let swap_client = CommandEnvironmentClient {
            runner,
            command: machine_swap_fact_mapper::COMMAND,
        };
        let swap = ExternalEnvironmentInspector {
            client: &swap_client,
            mapper: &MachineSwapEnvironmentFactMapper,
            clock: self.clock,
        };
        let load_client = CommandEnvironmentClient {
            runner,
            command: machine_load_fact_mapper::COMMAND,
        };
        let load = ExternalEnvironmentInspector {
            client: &load_client,
            mapper: &MachineLoadEnvironmentFactMapper,
            clock: self.clock,
        };
        let storage_client = CommandEnvironmentClient {
            runner,
            command: machine_storage_fact_mapper::COMMAND,
        };
        let storage = ExternalEnvironmentInspector {
            client: &storage_client,
            mapper: &MachineStorageEnvironmentFactMapper,
            clock: self.clock,
        };
        let environment = CompositeEnvironmentInspector {
            inspectors: &[&branch, &memory, &swap, &load, &storage],
        };
        let state = state_folder(self.xdg_state_home.as_deref(), home);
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
            clock: self.clock,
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
        let journals = JournalEnvironmentClient::new(
            self.reader,
            state.as_deref().map(|state| state.join("journal")),
        );
        let events = HarnessEventEnvironmentFactMapper::default();
        let harnesses = ExternalEnvironmentInspector {
            client: &journals,
            mapper: &events,
            clock: self.clock,
        };
        let reported = CompositeEnvironmentInspector {
            inspectors: &[&harnesses],
        };
        let recording = SavingEnvironmentInspector {
            inner: &reported,
            store: &facts,
        };
        let pause = (self.interval_pause)(JOURNALS_READ_EVERY);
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
