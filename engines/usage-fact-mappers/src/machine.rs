#[cfg(test)]
mod tests;

use crate::pieces::number;
use environment::{EnvironmentFact, Subject};
use usage::{Amount, Load, Machine};

pub fn machine(facts: &[EnvironmentFact]) -> Machine {
    let reading = |key: &str| {
        facts
            .iter()
            .find(|fact| fact.identity.subject == Subject::Machine && fact.identity.key == key)
    };
    let amount = |key: &str| {
        let fact = reading(key)?;
        Some(Amount {
            used: number(fact, "used_bytes")?,
            total: Some(number(fact, "total_bytes")?),
        })
    };
    Machine {
        memory: amount("machine.memory"),
        swap: amount("machine.swap"),
        storage: amount("machine.storage"),
        load: reading("machine.load").and_then(|load| {
            Some(Load {
                one_minute: number(load, "one_minute")?,
                cores: number(load, "cores")?,
            })
        }),
    }
}
