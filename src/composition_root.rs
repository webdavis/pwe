#[cfg(test)]
mod tests;

use crate::agent_command::AgentCommand;
use crate::command::{Answer, Commands};
use crate::env_command::EnvCommand;
use crate::rex_command::RexCommand;
use crate::rex_config::EmbeddedRexConfig;
use crate::rex_session_start::RexSessionStart;
use crate::service_command::ServiceCommand;
use crate::session_listing::session_listing;
use crate::state_folder::state_folder;
use environment::{
    CommandRunner, CompositeEnvironmentInspector, EnvironmentInspector,
    ExternalEnvironmentInspector, FactCachePolicy, FactStore, FallbackEnvironmentInspector,
    FileReader, JournalEnvironmentClient, LocalEnvironmentInspector, SQLiteFactStore,
    ScopedEnvironmentInspector, Subject,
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
use fact_gatherers::{
    EnvironmentInspectorFactGathererAdapter, FactGathererComposite, FactGathererRecordDecorator,
};
use service::{EnvironmentMonitor, InspectionFailureLog, InspectionTrigger};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const JOURNAL_READ_AT_MOST: Duration = Duration::from_secs(1);
const GITHUB_ASKED_EVERY: Duration = Duration::from_secs(15);

pub type StartFileChangeTrigger =
    dyn Fn(Option<&Path>, Duration) -> Box<dyn InspectionTrigger> + Sync;
pub type StartIntervalTrigger = dyn Fn(Duration) -> Box<dyn InspectionTrigger> + Sync;

pub struct CompositionRoot<'a> {
    pub runner: &'a (dyn CommandRunner + Sync),
    pub reader: &'a (dyn FileReader + Sync),
    pub current_time: &'a (dyn Fn() -> SystemTime + Sync),
    pub log: &'a (dyn InspectionFailureLog + Sync),
    pub file_change_trigger: &'a StartFileChangeTrigger,
    pub interval_trigger: &'a StartIntervalTrigger,
    pub pwe: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub folder: String,
    pub xdg_state_home: Option<OsString>,
    pub rex_block: Option<OsString>,
    pub rex_bin_dir: Option<OsString>,
}

impl CompositionRoot<'_> {
    pub fn run(&self, arguments: &[String]) -> Answer {
        let runner: &dyn CommandRunner = self.runner;
        let current_time: &dyn Fn() -> SystemTime = self.current_time;
        let home = self.home.as_deref();
        let (branch_client, branch_mapper) = GitBranchEnvironmentFactMapper::with_client(
            runner,
            Subject::Folder {
                path: self.folder.clone(),
            },
        );
        let branch = ExternalEnvironmentInspector {
            client: &branch_client,
            mapper: &branch_mapper,
            current_time,
        };
        let (memory_client, memory_mapper) =
            MachineMemoryEnvironmentFactMapper::with_client(runner);
        let memory = ExternalEnvironmentInspector {
            client: &memory_client,
            mapper: &memory_mapper,
            current_time,
        };
        let (swap_client, swap_mapper) = MachineSwapEnvironmentFactMapper::with_client(runner);
        let swap = ExternalEnvironmentInspector {
            client: &swap_client,
            mapper: &swap_mapper,
            current_time,
        };
        let (load_client, load_mapper) = MachineLoadEnvironmentFactMapper::with_client(runner);
        let load = ExternalEnvironmentInspector {
            client: &load_client,
            mapper: &load_mapper,
            current_time,
        };
        let (storage_client, storage_mapper) =
            MachineStorageEnvironmentFactMapper::with_client(runner);
        let storage = ExternalEnvironmentInspector {
            client: &storage_client,
            mapper: &storage_mapper,
            current_time,
        };
        let environment = CompositeEnvironmentInspector {
            inspectors: &[&branch, &memory, &swap, &load, &storage],
        };
        let state = state_folder(self.xdg_state_home.as_deref(), home);
        let saved = state
            .as_deref()
            .map(|state| state.join("environment.sqlite"));
        let facts = SQLiteFactStore::at(saved.clone());
        let list = || {
            session_listing(
                FactStore::retrieve(&facts),
                FactCachePolicy::ONE_DAY,
                current_time(),
            )
        };
        let agents = AgentCommand { list: &list, home };
        let remembered = LocalEnvironmentInspector {
            store: &facts,
            policy: FactCachePolicy::ONE_DAY,
            current_time,
        };
        let saving = || remembered.save(environment.inspect());
        let falling_back = FallbackEnvironmentInspector {
            primary: &saving,
            fallback: &remembered,
        };
        let sessions = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &|identity| HarnessEventEnvironmentFactMapper::reports(&identity.subject),
        };
        let recent = LocalEnvironmentInspector {
            store: &facts,
            policy: FactCachePolicy::FIVE_MINUTES,
            current_time,
        };
        let pull_requests = ScopedEnvironmentInspector {
            inner: &recent,
            scope: &|identity| GitHubPullRequestEnvironmentFactMapper::reports(&identity.subject),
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
            current_time,
        };
        let record_harnesses = || {
            let facts = SQLiteFactStore::at(saved.clone());
            let journal = state.as_deref().map(|state| state.join("journal"));
            let journal_changed =
                (self.file_change_trigger)(journal.as_deref(), JOURNAL_READ_AT_MOST);
            let journals = JournalEnvironmentClient::new(self.reader, journal);
            let events = HarnessEventEnvironmentFactMapper::default();
            let harnesses = ExternalEnvironmentInspector {
                client: &journals,
                mapper: &events,
                current_time: self.current_time,
            };
            let remembered = LocalEnvironmentInspector {
                store: &facts,
                policy: FactCachePolicy::ONE_DAY,
                current_time: self.current_time,
            };
            let harnesses = EnvironmentInspectorFactGathererAdapter {
                inspector: &harnesses,
            };
            EnvironmentMonitor {
                gatherer: &FactGathererRecordDecorator {
                    gatherer: &harnesses,
                    record: &remembered,
                },
                trigger: journal_changed.as_ref(),
                log: self.log,
            }
            .run();
        };
        let record_github = || {
            let facts = SQLiteFactStore::at(saved.clone());
            let (github_client, github_mapper) =
                GitHubPullRequestEnvironmentFactMapper::with_client(self.runner);
            let github = ExternalEnvironmentInspector {
                client: &github_client,
                mapper: &github_mapper,
                current_time: self.current_time,
            };
            let recent = LocalEnvironmentInspector {
                store: &facts,
                policy: FactCachePolicy::FIVE_MINUTES,
                current_time: self.current_time,
            };
            let github = EnvironmentInspectorFactGathererAdapter { inspector: &github };
            let asked_again = (self.interval_trigger)(GITHUB_ASKED_EVERY);
            EnvironmentMonitor {
                gatherer: &FactGathererRecordDecorator {
                    gatherer: &github,
                    record: &recent,
                },
                trigger: asked_again.as_ref(),
                log: self.log,
            }
            .run();
        };
        let service_log = home.map(|home| home.join("Library/Logs/pwe-service.log"));
        let service = ServiceCommand {
            jobs: &[&record_harnesses, &record_github],
            pwe: self.pwe.as_deref(),
            log: service_log.as_deref(),
        };
        let session_start = RexSessionStart {
            runner,
            block: self.rex_block.as_deref(),
            bin_dir: self.rex_bin_dir.as_deref(),
        };
        let session_start = |agent: &str| session_start.text(agent);
        let rex = RexCommand {
            config: &EmbeddedRexConfig,
            pwe: self.pwe.as_deref(),
            session_start: &session_start,
        };
        Commands {
            nouns: &[&rex, &agents, &env, &service],
        }
        .run(arguments)
    }
}
