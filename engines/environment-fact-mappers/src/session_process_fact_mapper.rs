#[cfg(test)]
mod tests;

use crate::process_listing::{COMMAND, processes};
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, InspectionFailure,
};
use std::time::SystemTime;

pub struct SessionProcessEnvironmentFactMapper {
    pub reported: Vec<(FactIdentity, u64, String)>,
}

impl SessionProcessEnvironmentFactMapper {
    pub fn with_client(
        runner: &dyn CommandRunner,
        reported: Vec<(FactIdentity, u64, String)>,
    ) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self { reported },
        )
    }
}

impl EnvironmentFactMapper for SessionProcessEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        None
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        let running = processes(answer)?;
        Ok(self
            .reported
            .iter()
            .map(|(identity, pid, started)| EnvironmentFact {
                identity: identity.clone(),
                value: FactValue::Text(
                    if running.contains(&(*pid, started.as_str())) {
                        "running"
                    } else {
                        "gone"
                    }
                    .to_string(),
                ),
                observed,
                since: None,
            })
            .collect())
    }
}
