#[cfg(test)]
mod tests;

use crate::machine;
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFactMapper, FactIdentity, InspectionFailure,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["df", "-k", "/System/Volumes/Data"];

const KEY: &str = "machine.storage";

pub struct MachineStorageEnvironmentFactMapper;

impl MachineStorageEnvironmentFactMapper {
    pub fn with_client(runner: &dyn CommandRunner) -> (CommandEnvironmentClient<'_>, Self) {
        (
            CommandEnvironmentClient {
                runner,
                command: COMMAND,
            },
            Self,
        )
    }
}

impl EnvironmentFactMapper for MachineStorageEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(machine::identity(KEY))
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<environment::EnvironmentFact>, InspectionFailure> {
        let pieces = answer.lines().nth(1).and_then(|volume| {
            let mut columns = volume.split_whitespace().skip(1);
            let total = kilobytes(columns.next()?)?;
            let available = kilobytes(columns.nth(1)?)?;
            Some(vec![
                ("total_bytes", total),
                ("available_bytes", available),
                ("used_bytes", total - available),
            ])
        });
        machine::fact_or_failure(KEY, pieces, observed, "df")
    }
}

fn kilobytes(column: &str) -> Option<f64> {
    column.parse::<f64>().ok().map(|blocks| blocks * 1_024.0)
}
