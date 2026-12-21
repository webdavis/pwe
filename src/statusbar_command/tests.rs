use super::StatusbarCommand;
use crate::command::Command;
use crate::statusbar::plain::plain;
use agent::Agent;
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    failing: Vec<String>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            vec![],
            self.failing
                .iter()
                .map(|message| message.clone().into())
                .collect(),
        )
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000)
}

fn no_agents() -> (Vec<Agent>, Vec<String>) {
    (vec![], vec![])
}

#[test]
fn statusbar_prints_one_row_196_columns_wide() {
    let gatherer = GathererStub { failing: vec![] };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &no_agents,
        current_time: &now,
    };

    let answer = command
        .run(&[])
        .map(|answer| (plain(&answer.output), answer.exit_code));

    assert_eq!(
        answer,
        Some((format!(" {}  Swap ? \n", "─".repeat(184)), 0))
    );
}

#[test]
fn statusbar_width_sets_the_rows_width() {
    let gatherer = GathererStub { failing: vec![] };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &no_agents,
        current_time: &now,
    };

    let output = command
        .run(&["--width", "40"])
        .map(|answer| plain(&answer.output));

    assert_eq!(output, Some(format!(" {}  Swap ? \n", "─".repeat(28))));
}

#[test]
fn statusbar_says_nothing_about_failed_sources_and_exits_0() {
    let gatherer = GathererStub {
        failing: vec!["machine.memory: memory_pressure: not installed".to_string()],
    };
    let agents_failing = || (vec![], vec!["saved facts: disk full".to_string()]);
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &agents_failing,
        current_time: &now,
    };

    let answer = command
        .run(&[])
        .map(|answer| (answer.error, answer.exit_code));

    assert_eq!(answer, Some((String::new(), 0)));
}

#[test]
fn statusbar_detail_prints_the_row_first() {
    let gatherer = GathererStub { failing: vec![] };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &no_agents,
        current_time: &now,
    };

    let answer = command
        .run(&["--detail"])
        .map(|answer| (plain(&answer.output), answer.exit_code));

    assert_eq!(
        answer,
        Some((format!(" {}  Swap ? \n", "─".repeat(184)), 0))
    );
}
