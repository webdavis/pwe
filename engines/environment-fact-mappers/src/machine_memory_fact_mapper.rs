#[cfg(test)]
mod tests;

use crate::machine;
use environment::{
    CommandEnvironmentClient, CommandRunner, EnvironmentFactMapper, FactIdentity, InspectionFailure,
};
use std::time::SystemTime;

const COMMAND: &[&str] = &["memory_pressure"];

const KEY: &str = "machine.memory";

pub struct MachineMemoryEnvironmentFactMapper;

impl MachineMemoryEnvironmentFactMapper {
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

impl EnvironmentFactMapper for MachineMemoryEnvironmentFactMapper {
    fn sole_identity(&self) -> Option<FactIdentity> {
        Some(machine::identity(KEY))
    }

    fn map(
        &self,
        answer: &str,
        observed: SystemTime,
    ) -> Result<Vec<environment::EnvironmentFact>, InspectionFailure> {
        machine::fact_or_failure(KEY, pieces(answer), observed, "memory_pressure")
    }
}

fn pieces(answer: &str) -> Option<Vec<(&'static str, f64)>> {
    let total = number_after(answer, "The system has ")?;
    let page = number_after(answer, "page size of ")?;
    let active = number_after(answer, "Pages active: ")? * page;
    let wired = number_after(answer, "Pages wired down: ")? * page;
    let compressed = number_after(answer, "Pages used by compressor: ")? * page;
    Some(vec![
        ("total_bytes", total),
        ("used_bytes", active + wired + compressed),
        ("active_bytes", active),
        ("wired_bytes", wired),
        ("compressed_bytes", compressed),
        (
            "free_percent",
            number_after(answer, "memory free percentage: ")?,
        ),
    ])
}

fn number_after(answer: &str, label: &str) -> Option<f64> {
    let rest = &answer[answer.find(label)? + label.len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
