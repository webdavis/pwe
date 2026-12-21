#[cfg(test)]
mod tests;

use super::badge::{Badge, badge, figure, label, meter_line, muted, secondary, usage};
use super::colours::{CPU, DISK, FIGURE, RAM, SWAP};
use environment::EnvironmentFact;
use usage_fact_mappers::machine;

const GIGABYTE: f64 = 1_073_741_824.0;
const MEGABYTE: f64 = 1_048_576.0;

pub fn ram(facts: &[EnvironmentFact]) -> Option<Badge> {
    let memory = machine(facts).memory?;
    let total = memory.total?;
    Some(badge(vec![
        label("RAM", RAM),
        meter_line(memory.share()?.percent, RAM),
        figure(
            &format!(
                "{}/{}G",
                (memory.used / GIGABYTE).round(),
                (total / GIGABYTE).round()
            ),
            FIGURE,
        ),
    ]))
}

pub fn swap(facts: &[EnvironmentFact]) -> Option<Badge> {
    let used = machine(facts).swap.map(|swap| swap.used);
    Some(badge(vec![
        label("Swap", SWAP),
        used.map_or_else(|| muted("?"), |used| figure(&amount(used), FIGURE)),
    ]))
}

pub fn disk(facts: &[EnvironmentFact]) -> Option<Badge> {
    let used = machine(facts).storage?.share()?;
    let mut fields = vec![label("Disk", DISK)];
    fields.extend(usage(used.percent, used.severity, DISK));
    fields.push(secondary("used"));
    Some(badge(fields))
}

pub fn cpu(facts: &[EnvironmentFact]) -> Option<Badge> {
    let busy = machine(facts).load?.share();
    Some(badge(vec![
        label("CPU", CPU),
        figure(&format!("{}%", busy.percent.round()), FIGURE),
    ]))
}

pub fn amount(bytes: f64) -> String {
    match bytes {
        GIGABYTE.. => format!("{}G", (bytes / GIGABYTE).round()),
        _ => format!("{}M", (bytes / MEGABYTE).round()),
    }
}
