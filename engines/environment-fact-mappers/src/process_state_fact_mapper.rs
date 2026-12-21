#[cfg(test)]
mod tests;

use crate::process_listing::{COMMAND, processes};
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, InspectionFailure,
};
use std::cell::RefCell;
use std::time::SystemTime;

#[derive(Default)]
pub struct ProcessStateEnvironmentFactMapper {
    reported: RefCell<Vec<(FactIdentity, u64, String)>>,
}

impl ProcessStateEnvironmentFactMapper {
    pub fn with_client(runner: &dyn CommandRunner) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self::default(),
        )
    }

    pub fn check(&self, reported: Vec<(FactIdentity, u64, String)>) {
        *self.reported.borrow_mut() = reported;
    }
}

impl EnvironmentFactMapper for ProcessStateEnvironmentFactMapper {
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
            .borrow()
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
