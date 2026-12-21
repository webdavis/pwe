#[cfg(test)]
mod tests;

use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFact, EnvironmentFactMapper, FactIdentity,
    FactValue, FailureKind, InspectionFailure, Subject,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &[
    "/usr/bin/env",
    "LC_ALL=C",
    "TZ=UTC",
    "/bin/ps",
    "-A",
    "-o",
    "pid=,lstart=",
];

pub struct SessionProcessEnvironmentFactMapper {
    pub reported: Vec<(Subject, u64, String)>,
}

impl SessionProcessEnvironmentFactMapper {
    pub fn with_client(
        runner: &dyn CommandRunner,
        reported: Vec<(Subject, u64, String)>,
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
        let running: Vec<(u64, &str)> = answer.lines().filter_map(process).collect();
        if running.is_empty() {
            return Err(InspectionFailure {
                identity: None,
                kind: FailureKind::Unreadable,
                message: "ps: unreadable answer".to_string(),
            });
        }
        Ok(self
            .reported
            .iter()
            .map(|(subject, pid, started)| EnvironmentFact {
                identity: FactIdentity {
                    subject: subject.clone(),
                    key: "session.process_state".to_string(),
                },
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

fn process(line: &str) -> Option<(u64, &str)> {
    let (pid, started) = line.trim().split_once(' ')?;
    Some((pid.parse().ok()?, started.trim()))
}
