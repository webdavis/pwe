#[cfg(test)]
mod tests;

use crate::agent_command::AgentCommand;
use crate::command::{Answer, Commands};
use crate::env_command::EnvCommand;
use crate::rex_command::RexCommand;
use crate::rex_config::EmbeddedRexConfig;
use crate::sqlite_fact_store::SQLiteFactStore;
use environment::{
    Clock, CommandEnvironmentClient, CommandRunner, CompositeEnvironmentInspector,
    ExternalEnvironmentInspector, FactCachePolicy, FallbackEnvironmentInspector,
    LocalEnvironmentInspector, SavingEnvironmentInspector, Subject, git_branch_fact_mapper,
    git_branch_fact_mapper::GitBranchFactMapper,
};
use std::path::PathBuf;
use std::time::Duration;

pub struct CompositionRoot<'a> {
    pub runner: &'a dyn CommandRunner,
    pub clock: &'a dyn Clock,
    pub pwe: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub folder: String,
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
        let facts =
            SQLiteFactStore::at(home.map(|home| home.join(".local/state/pwe/environment.sqlite")));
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
        let env = EnvCommand {
            inspector: &falling_back,
            history: &facts,
        };
        Commands {
            nouns: &[&rex, &agents, &env],
        }
        .run(arguments)
    }
}
