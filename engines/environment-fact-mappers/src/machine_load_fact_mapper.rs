#[cfg(test)]
mod tests;

use crate::machine;
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFactMapper, FactIdentity, InspectionFailure,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["sysctl", "-n", "vm.loadavg", "hw.logicalcpu"];

const KEY: &str = "machine.load";

pub struct MachineLoadEnvironmentFactMapper;

impl MachineLoadEnvironmentFactMapper {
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

impl EnvironmentFactMapper for MachineLoadEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(machine::identity(KEY))
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<environment::EnvironmentFact>, InspectionFailure> {
        let numbers: Vec<f64> = answer
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect();
        let pieces = match numbers[..] {
            [one, five, fifteen, cores] => Some(vec![
                ("one_minute", one),
                ("five_minutes", five),
                ("fifteen_minutes", fifteen),
                ("cores", cores),
            ]),
            _ => None,
        };
        machine::fact_or_failure(KEY, pieces, observed, "sysctl vm.loadavg")
    }
}
