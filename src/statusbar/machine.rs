#[cfg(test)]
mod tests;

use super::badge::{Badge, badge, figure, label, meter_line, muted, secondary, usage};
use super::colours::{CPU, DISK, FIGURE, RAM, SWAP};
use super::pieces::number;
use environment::{EnvironmentFact, Subject};

const GIGABYTE: f64 = 1_073_741_824.0;
const MEGABYTE: f64 = 1_048_576.0;

pub fn ram(facts: &[EnvironmentFact]) -> Option<Badge> {
    let memory = machine(facts, "machine.memory")?;
    let total = number(memory, "total_bytes")?;
    let used = number(memory, "used_bytes")?;
    Some(badge(vec![
        label("RAM", RAM),
        meter_line(used / total * 100.0, RAM),
        figure(
            &format!(
                "{}/{}G",
                (used / GIGABYTE).round(),
                (total / GIGABYTE).round()
            ),
            FIGURE,
        ),
    ]))
}

pub fn swap(facts: &[EnvironmentFact]) -> Option<Badge> {
    let used = machine(facts, "machine.swap").and_then(|swap| number(swap, "used_bytes"));
    Some(badge(vec![
        label("Swap", SWAP),
        used.map_or_else(|| muted("?"), |used| figure(&amount(used), FIGURE)),
    ]))
}

pub fn disk(facts: &[EnvironmentFact]) -> Option<Badge> {
    let storage = machine(facts, "machine.storage")?;
    let used = number(storage, "used_bytes")? / number(storage, "total_bytes")? * 100.0;
    let mut fields = vec![label("Disk", DISK)];
    fields.extend(usage(used, DISK));
    fields.push(secondary("used"));
    Some(badge(fields))
}

pub fn cpu(facts: &[EnvironmentFact]) -> Option<Badge> {
    let load = machine(facts, "machine.load")?;
    let busy = number(load, "one_minute")? / number(load, "cores")? * 100.0;
    Some(badge(vec![
        label("CPU", CPU),
        figure(&format!("{}%", busy.round()), FIGURE),
    ]))
}

pub fn amount(bytes: f64) -> String {
    match bytes {
        GIGABYTE.. => format!("{}G", (bytes / GIGABYTE).round()),
        _ => format!("{}M", (bytes / MEGABYTE).round()),
    }
}

pub fn machine<'a>(facts: &'a [EnvironmentFact], key: &str) -> Option<&'a EnvironmentFact> {
    facts
        .iter()
        .find(|fact| fact.identity.subject == Subject::Machine && fact.identity.key == key)
}
