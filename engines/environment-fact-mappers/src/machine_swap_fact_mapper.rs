#[cfg(test)]
mod tests;

use crate::machine;
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFactMapper, FactIdentity, InspectionFailure,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["sysctl", "-n", "vm.swapusage"];

const KEY: &str = "machine.swap";

pub struct MachineSwapEnvironmentFactMapper;

impl MachineSwapEnvironmentFactMapper {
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

impl EnvironmentFactMapper for MachineSwapEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(machine::identity(KEY))
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<environment::EnvironmentFact>, InspectionFailure> {
        let pieces = bytes_after(answer, "total = ")
            .zip(bytes_after(answer, "used = "))
            .map(|(total, used)| vec![("total_bytes", total), ("used_bytes", used)]);
        machine::fact_or_failure(KEY, pieces, observed, "sysctl vm.swapusage")
    }
}

fn bytes_after(answer: &str, label: &str) -> Option<f64> {
    let amount = answer[answer.find(label)? + label.len()..]
        .split_whitespace()
        .next()?;
    let unit = match amount.chars().last()? {
        'K' => 1_024.0,
        'M' => 1_048_576.0,
        'G' => 1_073_741_824.0,
        _ => return None,
    };
    let number: f64 = amount[..amount.len() - 1].parse().ok()?;
    Some((number * unit).round())
}
