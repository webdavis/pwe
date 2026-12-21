#[cfg(test)]
mod tests;

use crate::process_listing::{COMMAND, processes};
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, InspectionFailure, Subject,
};
use std::time::SystemTime;

pub struct ServiceProcessEnvironmentFactMapper {
    pub pid: u64,
    pub started: String,
}

impl ServiceProcessEnvironmentFactMapper {
    pub fn with_client(
        runner: &dyn CommandRunner,
        pid: u64,
        started: String,
    ) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self { pid, started },
        )
    }
}

impl EnvironmentFactMapper for ServiceProcessEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let running = processes(answer)?.contains(&(self.pid, self.started.as_str()));
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Machine,
                key: "service.state".to_string(),
            },
            value: FactValue::Text(if running { "running" } else { "stopped" }.to_string()),
            observed,
            since: None,
        }])
    }
}
