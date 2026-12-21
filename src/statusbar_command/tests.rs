use super::StatusbarCommand;
use crate::command::Command;
use crate::statusbar::plain::plain;
use agent::{Agent, State};
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::error::Error;
use std::path::{Path, PathBuf};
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
        home: None,
    };

    let answer = command
        .run(&[])
        .map(|answer| (plain(&answer.output), answer.exit_code));

    assert_eq!(
        answer,
        Some((format!(" {} Swap ?\n", "─".repeat(186)), 0))
    );
}

#[test]
fn statusbar_width_sets_the_rows_width() {
    let gatherer = GathererStub { failing: vec![] };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &no_agents,
        current_time: &now,
        home: None,
    };

    let output = command
        .run(&["--width", "40"])
        .map(|answer| plain(&answer.output));

    assert_eq!(output, Some(format!(" {} Swap ?\n", "─".repeat(30))));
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
        home: None,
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
        home: None,
    };

    let answer = command
        .run(&["--detail"])
        .map(|answer| (plain(&answer.output), answer.exit_code));

    assert_eq!(
        answer,
        Some((format!(" {} Swap ?\n", "─".repeat(186)), 0))
    );
}

#[test]
fn statusbar_detail_width_sets_the_rows_width_and_the_detail_follows() {
    let gatherer = GathererStub { failing: vec![] };
    let one_done = || {
        let mut agent = Agent::new(
            "omp".to_string(),
            "01a2".to_string(),
            State::Done,
            now() - Duration::from_secs(300),
        );
        agent.folder = Some(PathBuf::from("/Users/me/site"));
        (vec![agent], vec![])
    };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &one_done,
        current_time: &now,
        home: Some(Path::new("/Users/me")),
    };

    let output = command
        .run(&["--detail", "--width", "40"])
        .map(|answer| plain(&answer.output))
        .unwrap_or_default();
    let lines: Vec<&str> = output.lines().collect();

    assert_eq!(lines[0].chars().count(), 40, "{output}");
    assert_eq!(lines[1..], ["Done", "   5m  ~/site  finished"], "{output}");
    assert!(output.ends_with('\n'), "{output:?}");
}

#[test]
fn statusbar_detail_without_a_width_cuts_the_detail_to_the_rows_196_columns() {
    let gatherer = GathererStub { failing: vec![] };
    let one_done = || {
        let mut agent = Agent::new(
            "omp".to_string(),
            "01a2".to_string(),
            State::Done,
            now() - Duration::from_secs(300),
        );
        agent.folder = Some(PathBuf::from(format!("/srv/{}", "deep/".repeat(50))));
        (vec![agent], vec![])
    };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &one_done,
        current_time: &now,
        home: None,
    };

    let output = command
        .run(&["--detail"])
        .map(|answer| plain(&answer.output))
        .unwrap_or_default();
    let lines: Vec<&str> = output.lines().collect();

    assert_eq!(lines[2].chars().count(), 196, "{output}");
    assert!(lines[2].ends_with("…  finished"), "{output}");
}

#[test]
fn words_statusbar_does_not_have_are_left_to_the_caller() {
    let gatherer = GathererStub { failing: vec![] };
    let command = StatusbarCommand {
        list: &gatherer,
        agents: &no_agents,
        current_time: &now,
        home: None,
    };

    for words in [
        &["--detail", "--width"][..],
        &["--wide"],
        &["--width", "40", "--detail"],
    ] {
        assert_eq!(command.run(words), None, "{words:?}");
    }
}
