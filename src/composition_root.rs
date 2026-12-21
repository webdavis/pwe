#[cfg(test)]
mod tests;

use crate::agent_command::AgentCommand;
use crate::clipboard_command::ClipboardCommand;
use crate::command::{Answer, Commands};
use crate::env_command::EnvCommand;
use crate::fact_gatherer_refresh_warning_decorator::FactGathererRefreshWarningDecorator;
use crate::fact_gatherer_service_warning_decorator::FactGathererServiceWarningDecorator;
use crate::fact_gatherer_without_ended_sessions_decorator::FactGathererWithoutEndedSessionsDecorator;
use crate::fallback_trigger_starter::FallbackTriggerStarter;
use crate::omp_usage_fact_gatherer::OmpUsageFactGatherer;
use crate::rex_command::RexCommand;
use crate::rex_config::EmbeddedRexConfig;
use crate::rex_session_start::RexSessionStart;
use crate::service_command::ServiceCommand;
use crate::service_state_fact_gatherer::ServiceStateFactGatherer;
use crate::service_warning_view::service_warning_view;
use crate::session_journal_fact_gatherer::SessionJournalFactGatherer;
use crate::session_process_fact_gatherer::SessionProcessFactGatherer;
use crate::state_folder::state_folder;
use crate::statusbar_command::StatusbarCommand;
use clipboard::ClipboardReader;
use environment::{
    CommandConversation, CommandEnvironmentClient, CommandRunner, EnvironmentFactMapper,
    EnvironmentHistory, EnvironmentMemory, ExternalEnvironmentInspector, FactIdentity, FileReader,
    LocalEnvironmentInspector, SQLiteFactStore, ScopedEnvironmentInspector,
    SessionJournalEnvironmentClient, Subject,
};
use environment_fact_mappers::{
    codex_usage_fact_mapper::CodexUsageEnvironmentFactMapper,
    git_branch_fact_mapper::GitBranchEnvironmentFactMapper,
    github_pull_request_fact_mapper::GitHubPullRequestEnvironmentFactMapper,
    harness_event_fact_mapper::HarnessEventEnvironmentFactMapper,
    machine_load_fact_mapper::MachineLoadEnvironmentFactMapper,
    machine_memory_fact_mapper::MachineMemoryEnvironmentFactMapper,
    machine_storage_fact_mapper::MachineStorageEnvironmentFactMapper,
    machine_swap_fact_mapper::MachineSwapEnvironmentFactMapper,
    omp_usage_fact_mapper::OmpUsageEnvironmentFactMapper,
    process_state_fact_mapper::ProcessStateEnvironmentFactMapper,
    service_start_fact_mapper::ServiceStartEnvironmentFactMapper,
};
use fact_gatherers::{
    EnvironmentInspectorFactGathererAdapter, FactGatherer, FactGathererComposite,
    FactGathererJoinComposite, FactGathererLogDecorator, FactGathererPerFileComposite,
    FactGathererRecordDecorator, FactGathererRefreshedDecorator, FactGathererStatusDecorator,
    FactGathererWithFallbackComposite, FactGathererWithFallbackForMissingComposite, FailureLog,
    FailureLogChangeDecorator,
};
use service::{EnvironmentMonitor, Trigger};
use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const JOURNAL_READ_EVERY: Duration = Duration::from_secs(1);
const GITHUB_ASKED_EVERY: Duration = Duration::from_secs(15);
const OMP_USAGE_ASKED_EVERY: Duration = Duration::from_secs(60);

pub type StartFileChangeTrigger<'a> =
    dyn Fn(Option<&Path>) -> Result<Box<dyn Trigger>, Box<dyn Error>> + Sync + 'a;
pub type StartIntervalTrigger<'a> = dyn Fn(Duration) -> Box<dyn Trigger> + Sync + 'a;

pub struct CompositionRoot<'a> {
    pub runner: &'a (dyn CommandRunner + Sync),
    pub conversation: &'a (dyn CommandConversation + Sync),
    pub reader: &'a (dyn FileReader + Sync),
    pub clipboard: &'a (dyn ClipboardReader + Sync),
    pub current_time: &'a (dyn Fn() -> SystemTime + Sync),
    pub log: &'a (dyn FailureLog + Sync),
    pub file_change_trigger: &'a StartFileChangeTrigger<'a>,
    pub interval_trigger: &'a StartIntervalTrigger<'a>,
    pub pwe: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub folder: String,
    pub xdg_state_home: Option<OsString>,
    pub rex_block: Option<OsString>,
    pub rex_bin_dir: Option<OsString>,
    pub process_id: u32,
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
        let state = state_folder(self.xdg_state_home.as_deref(), home);
        let saved = state
            .as_deref()
            .map(|state| state.join("environment.sqlite"));
        let facts = SQLiteFactStore::at(saved.clone());
        let remembered = LocalEnvironmentInspector {
            store: &facts,
            current_time,
        };
        let saved_sessions = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &|identity| HarnessEventEnvironmentFactMapper::reports(&identity.subject),
        };
        let saved_sessions = EnvironmentInspectorFactGathererAdapter {
            inspector: &saved_sessions,
        };
        let session_journal =
            |file: &Path| journal_gatherer(self.reader, &remembered, current_time, file);
        let journals = FactGathererPerFileComposite::new(
            self.reader,
            state.as_deref().map(|state| state.join("journal")),
            &session_journal,
        );
        let journals = FactGathererRecordDecorator {
            gatherer: &journals,
            record: &remembered,
        };
        let session_facts = FactGathererJoinComposite {
            saved: &saved_sessions,
            fresh: &journals,
        };
        let session_facts = FactGathererWithoutEndedSessionsDecorator {
            gatherer: &session_facts,
        };
        let service_saved = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &|identity| {
                identity.subject == Subject::Machine
                    && matches!(
                        identity.key.as_str(),
                        "service.process" | "github.refreshed"
                    )
            },
        };
        let service_saved = EnvironmentInspectorFactGathererAdapter {
            inspector: &service_saved,
        };
        let (process_client, process_mapper) =
            ProcessStateEnvironmentFactMapper::with_client(runner);
        let process_check = ExternalEnvironmentInspector {
            client: &process_client,
            mapper: &process_mapper,
            current_time,
        };
        let process_check = EnvironmentInspectorFactGathererAdapter {
            inspector: &process_check,
        };
        let service_state = ServiceStateFactGatherer {
            saved: &remembered,
            processes: &process_mapper,
            check: &process_check,
            current_time,
        };
        let service = FactGathererComposite {
            gatherers: &[&service_saved, &service_state],
        };
        let listed_agents = FactGathererComposite {
            gatherers: &[&session_facts, &service],
        };
        let listed_agents = FactGathererServiceWarningDecorator {
            gatherer: &listed_agents,
            words: &service_warning_view,
        };
        let listed_agents = FactGathererRefreshWarningDecorator {
            gatherer: &listed_agents,
            current_time,
            words: &service_warning_view,
        };
        let list = || {
            let (facts, failures) = listed_agents.gather();
            (
                agent::list(agent_fact_mappers::sessions(&facts)),
                failures.iter().map(|failure| failure.to_string()).collect(),
            )
        };
        let history = |session: &str, since: SystemTime, until: SystemTime| match remembered
            .inspect_between(since, until)
        {
            Ok(facts) => (agent_fact_mappers::story(&facts, session), vec![]),
            Err(failure) => (vec![], vec![failure.to_string()]),
        };
        let agents = AgentCommand {
            list: &list,
            history: &history,
            current_time,
            home,
        };
        let names = |named: Option<FactIdentity>| {
            move |identity: &FactIdentity| named.as_ref() == Some(identity)
        };
        let names_branch = names(branch_mapper.sole_identity());
        let branch_remembered = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &names_branch,
        };
        let branch = EnvironmentInspectorFactGathererAdapter { inspector: &branch };
        let branch_remembered = EnvironmentInspectorFactGathererAdapter {
            inspector: &branch_remembered,
        };
        let branch = FactGathererWithFallbackComposite {
            primary: &branch,
            fallback: &branch_remembered,
        };
        let names_memory = names(memory_mapper.sole_identity());
        let memory_remembered = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &names_memory,
        };
        let memory = EnvironmentInspectorFactGathererAdapter { inspector: &memory };
        let memory_remembered = EnvironmentInspectorFactGathererAdapter {
            inspector: &memory_remembered,
        };
        let memory = FactGathererWithFallbackComposite {
            primary: &memory,
            fallback: &memory_remembered,
        };
        let names_swap = names(swap_mapper.sole_identity());
        let swap_remembered = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &names_swap,
        };
        let swap = EnvironmentInspectorFactGathererAdapter { inspector: &swap };
        let swap_remembered = EnvironmentInspectorFactGathererAdapter {
            inspector: &swap_remembered,
        };
        let swap = FactGathererWithFallbackComposite {
            primary: &swap,
            fallback: &swap_remembered,
        };
        let names_load = names(load_mapper.sole_identity());
        let load_remembered = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &names_load,
        };
        let load = EnvironmentInspectorFactGathererAdapter { inspector: &load };
        let load_remembered = EnvironmentInspectorFactGathererAdapter {
            inspector: &load_remembered,
        };
        let load = FactGathererWithFallbackComposite {
            primary: &load,
            fallback: &load_remembered,
        };
        let names_storage = names(storage_mapper.sole_identity());
        let storage_remembered = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &names_storage,
        };
        let storage = EnvironmentInspectorFactGathererAdapter {
            inspector: &storage,
        };
        let storage_remembered = EnvironmentInspectorFactGathererAdapter {
            inspector: &storage_remembered,
        };
        let storage = FactGathererWithFallbackComposite {
            primary: &storage,
            fallback: &storage_remembered,
        };
        let here = FactGathererComposite {
            gatherers: &[&branch, &memory, &swap, &load, &storage],
        };
        let recorded = FactGathererRecordDecorator {
            gatherer: &here,
            record: &remembered,
        };
        let pull_requests = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &|identity| GitHubPullRequestEnvironmentFactMapper::reports(&identity.subject),
        };
        let pull_requests = EnvironmentInspectorFactGathererAdapter {
            inspector: &pull_requests,
        };
        let listed = FactGathererComposite {
            gatherers: &[&recorded, &session_facts, &pull_requests, &service],
        };
        let listed = FactGathererServiceWarningDecorator {
            gatherer: &listed,
            words: &service_warning_view,
        };
        let listed = FactGathererRefreshWarningDecorator {
            gatherer: &listed,
            current_time,
            words: &service_warning_view,
        };
        let (github_client, github_mapper) =
            GitHubPullRequestEnvironmentFactMapper::with_client(runner);
        let github = ExternalEnvironmentInspector {
            client: &github_client,
            mapper: &github_mapper,
            current_time,
        };
        let github = EnvironmentInspectorFactGathererAdapter { inspector: &github };
        let github = FactGathererRefreshedDecorator {
            gatherer: &github,
            refreshed: FactIdentity {
                subject: Subject::Machine,
                key: "github.refreshed".to_string(),
            },
            current_time,
        };
        let github = FactGathererRecordDecorator {
            gatherer: &github,
            record: &remembered,
        };
        let service_process_saved = ScopedEnvironmentInspector {
            inner: &remembered,
            scope: &|identity| {
                identity.subject == Subject::Machine && identity.key == "service.process"
            },
        };
        let service_process_saved = EnvironmentInspectorFactGathererAdapter {
            inspector: &service_process_saved,
        };
        let service_without_refreshed = FactGathererComposite {
            gatherers: &[&service_process_saved, &service_state],
        };
        let listed_fetching_remote = FactGathererComposite {
            gatherers: &[
                &recorded,
                &session_facts,
                &github,
                &service_without_refreshed,
            ],
        };
        let listed_fetching_remote = FactGathererServiceWarningDecorator {
            gatherer: &listed_fetching_remote,
            words: &service_warning_view,
        };
        let env = EnvCommand {
            list: &listed,
            list_fetching_remote: &listed_fetching_remote,
            history: &remembered,
            current_time,
        };
        let statusbar = StatusbarCommand {
            list: &listed,
            agents: &list,
            current_time,
            home,
        };
        let record_harnesses = || {
            let facts = SQLiteFactStore::at(saved.clone());
            let journal = state.as_deref().map(|state| state.join("journal"));
            let journal_changed = FallbackTriggerStarter {
                primary: &|| (self.file_change_trigger)(journal.as_deref()),
                fallback: &|| (self.interval_trigger)(JOURNAL_READ_EVERY),
                log: self.log,
            }
            .start();
            let remembered = LocalEnvironmentInspector {
                store: &facts,
                current_time: self.current_time,
            };
            let session_journal =
                |file: &Path| journal_gatherer(self.reader, &remembered, self.current_time, file);
            let harnesses =
                FactGathererPerFileComposite::new(self.reader, journal, &session_journal);
            let recorded = FactGathererRecordDecorator {
                gatherer: &harnesses,
                record: &remembered,
            };
            let changed_failures = FailureLogChangeDecorator::new(self.log);
            EnvironmentMonitor {
                gatherer: &FactGathererLogDecorator {
                    gatherer: &recorded,
                    log: &changed_failures,
                },
                trigger: journal_changed.as_ref(),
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
            let remembered = LocalEnvironmentInspector {
                store: &facts,
                current_time: self.current_time,
            };
            let github = EnvironmentInspectorFactGathererAdapter { inspector: &github };
            let github = FactGathererRefreshedDecorator {
                gatherer: &github,
                refreshed: FactIdentity {
                    subject: Subject::Machine,
                    key: "github.refreshed".to_string(),
                },
                current_time: self.current_time,
            };
            let asked_again = (self.interval_trigger)(GITHUB_ASKED_EVERY);
            let github = FactGathererRecordDecorator {
                gatherer: &github,
                record: &remembered,
            };
            let (process_client, process_mapper) =
                ProcessStateEnvironmentFactMapper::with_client(self.runner);
            let process_check = ExternalEnvironmentInspector {
                client: &process_client,
                mapper: &process_mapper,
                current_time: self.current_time,
            };
            let process_check = EnvironmentInspectorFactGathererAdapter {
                inspector: &process_check,
            };
            let processes = SessionProcessFactGatherer {
                saved: &remembered,
                processes: &process_mapper,
                check: &process_check,
            };
            let processes = FactGathererRecordDecorator {
                gatherer: &processes,
                record: &remembered,
            };
            let pid = self.process_id.to_string();
            let service_start_command = ServiceStartEnvironmentFactMapper::command(&pid);
            let service_start_client = CommandEnvironmentClient {
                runner: self.runner,
                command: &service_start_command,
            };
            let service_start_mapper = ServiceStartEnvironmentFactMapper {
                pid: self.process_id.into(),
            };
            let service_process = ExternalEnvironmentInspector {
                client: &service_start_client,
                mapper: &service_start_mapper,
                current_time: self.current_time,
            };
            let service_process = EnvironmentInspectorFactGathererAdapter {
                inspector: &service_process,
            };
            let service_process = FactGathererRecordDecorator {
                gatherer: &service_process,
                record: &remembered,
            };
            let recorded = FactGathererComposite {
                gatherers: &[&service_process, &github, &processes],
            };
            let changed_failures = FailureLogChangeDecorator::new(self.log);
            EnvironmentMonitor {
                gatherer: &FactGathererLogDecorator {
                    gatherer: &recorded,
                    log: &changed_failures,
                },
                trigger: asked_again.as_ref(),
            }
            .run();
        };
        let record_usage = || {
            let facts = SQLiteFactStore::at(saved.clone());
            let remembered = LocalEnvironmentInspector {
                store: &facts,
                current_time: self.current_time,
            };
            let (omp_client, omp_mapper) = OmpUsageEnvironmentFactMapper::with_client(self.runner);
            let omp = OmpUsageFactGatherer {
                client: &omp_client,
                mapper: &omp_mapper,
            };
            let (codex_client, codex_mapper) =
                CodexUsageEnvironmentFactMapper::with_client(self.conversation);
            let codex = ExternalEnvironmentInspector {
                client: &codex_client,
                mapper: &codex_mapper,
                current_time: self.current_time,
            };
            let codex = EnvironmentInspectorFactGathererAdapter { inspector: &codex };
            let usage = FactGathererWithFallbackForMissingComposite {
                primary: &omp,
                fallback: &codex,
                wanted: &CodexUsageEnvironmentFactMapper::reports,
            };
            let usage = FactGathererRecordDecorator {
                gatherer: &usage,
                record: &remembered,
            };
            let asked_again = (self.interval_trigger)(OMP_USAGE_ASKED_EVERY);
            let changed_failures = FailureLogChangeDecorator::new(self.log);
            EnvironmentMonitor {
                gatherer: &FactGathererLogDecorator {
                    gatherer: &usage,
                    log: &changed_failures,
                },
                trigger: asked_again.as_ref(),
            }
            .run();
        };
        let service_log = home.map(|home| home.join("Library/Logs/pwe-service.log"));
        let service = ServiceCommand {
            jobs: &[&record_harnesses, &record_github, &record_usage],
            pwe: self.pwe.as_deref(),
            log: service_log.as_deref(),
        };
        let session_start = RexSessionStart {
            runner,
            block: self.rex_block.as_deref(),
            bin_dir: self.rex_bin_dir.as_deref(),
        };
        let session_start = |agent: &str| session_start.text(agent);
        let clipboard = ClipboardCommand {
            reader: self.clipboard,
        };
        let rex = RexCommand {
            config: &EmbeddedRexConfig,
            pwe: self.pwe.as_deref(),
            session_start: &session_start,
        };
        Commands {
            nouns: &[&rex, &agents, &env, &statusbar, &clipboard, &service],
        }
        .run(arguments)
    }
}

fn journal_gatherer<'a>(
    reader: &'a dyn FileReader,
    saved: &'a dyn EnvironmentMemory,
    current_time: &'a dyn Fn() -> SystemTime,
    file: &Path,
) -> Box<dyn FactGatherer + 'a> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let mapper = HarnessEventEnvironmentFactMapper::of_journal(&name);
    let status = mapper.as_ref().map(|mapper| FactIdentity {
        subject: mapper.session(),
        key: "journal.status".to_string(),
    });
    let gatherer = SessionJournalFactGatherer::new(
        SessionJournalEnvironmentClient::new(reader, file.to_path_buf()),
        mapper,
        file.to_path_buf(),
        saved,
        current_time,
    );
    match status {
        Some(status) => Box::new(FactGathererStatusDecorator {
            gatherer,
            status,
            current_time,
        }),
        None => Box::new(gatherer),
    }
}
