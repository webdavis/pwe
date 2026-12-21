use super::ServiceStateFactGatherer;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentMemory, FactIdentity, FactValue, FailureKind,
    InspectionFailure, SourceFailure, Subject,
};
use fact_gatherers::FactGatherer;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

struct RunnerSpy {
    ran: RefCell<Vec<Vec<String>>>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        self.ran
            .borrow_mut()
            .push(words.iter().map(|word| word.to_string()).collect());
        Ok("  777 Fri Dec 18 07:30:51 2026    \n".to_string())
    }
}

struct MemoryStub {
    recalled: Result<Option<EnvironmentFact>, InspectionFailure>,
}

impl EnvironmentMemory for MemoryStub {
    fn recall(
        &self,
        identity: &FactIdentity,
    ) -> Result<Option<EnvironmentFact>, InspectionFailure> {
        assert_eq!(identity, &machine("service.process"));
        self.recalled.clone()
    }
}

fn runner() -> RunnerSpy {
    RunnerSpy {
        ran: RefCell::new(vec![]),
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000)
}

fn machine(key: &str) -> FactIdentity {
    FactIdentity {
        subject: Subject::Machine,
        key: key.to_string(),
    }
}

fn service_state(state: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: machine("service.state"),
        value: FactValue::Text(state.to_string()),
        observed: now(),
        since: None,
    }
}

#[test]
fn a_service_that_never_saved_its_process_has_never_started_and_nothing_is_run() {
    let runner = runner();
    let saved = MemoryStub { recalled: Ok(None) };

    let (facts, failures) = ServiceStateFactGatherer {
        saved: &saved,
        runner: &runner,
        current_time: &now,
    }
    .gather();

    assert_eq!(facts, [service_state("never_started")]);
    assert!(failures.is_empty());
    assert!(runner.ran.borrow().is_empty());
}

#[test]
fn a_service_that_saved_its_process_is_checked_against_the_process_listing() {
    let runner = runner();
    let saved = MemoryStub {
        recalled: Ok(Some(EnvironmentFact {
            identity: machine("service.process"),
            value: FactValue::Pieces(BTreeMap::from([
                ("pid".to_string(), FactValue::Number(777.0)),
                (
                    "started".to_string(),
                    FactValue::Text("Fri Dec 18 07:30:51 2026".to_string()),
                ),
            ])),
            observed: SystemTime::UNIX_EPOCH,
            since: Some(SystemTime::UNIX_EPOCH),
        })),
    };

    let (facts, failures) = ServiceStateFactGatherer {
        saved: &saved,
        runner: &runner,
        current_time: &now,
    }
    .gather();

    assert_eq!(facts, [service_state("running")]);
    assert!(failures.is_empty());
    assert_eq!(
        *runner.ran.borrow(),
        [[
            "/usr/bin/env",
            "LC_ALL=C",
            "TZ=UTC",
            "/bin/ps",
            "-A",
            "-o",
            "pid=,lstart="
        ]]
    );
}

#[test]
fn a_failure_to_recall_the_saved_process_is_its_one_failure_and_runs_nothing() {
    let runner = runner();
    let saved = MemoryStub {
        recalled: Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "saved facts: disk full".to_string(),
        }),
    };

    let (facts, failures) = ServiceStateFactGatherer {
        saved: &saved,
        runner: &runner,
        current_time: &now,
    }
    .gather();

    assert!(facts.is_empty());
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        ["saved facts: disk full"]
    );
    assert!(runner.ran.borrow().is_empty());
}

#[test]
fn a_service_process_saved_without_its_pieces_has_never_started_and_nothing_is_run() {
    let runner = runner();
    let saved = MemoryStub {
        recalled: Ok(Some(EnvironmentFact {
            identity: machine("service.process"),
            value: FactValue::Text("777".to_string()),
            observed: SystemTime::UNIX_EPOCH,
            since: Some(SystemTime::UNIX_EPOCH),
        })),
    };

    let (facts, failures) = ServiceStateFactGatherer {
        saved: &saved,
        runner: &runner,
        current_time: &now,
    }
    .gather();

    assert_eq!(facts, [service_state("never_started")]);
    assert!(failures.is_empty());
    assert!(runner.ran.borrow().is_empty());
}

#[test]
fn a_service_process_saved_without_its_start_has_never_started_and_nothing_is_run() {
    let runner = runner();
    let saved = MemoryStub {
        recalled: Ok(Some(EnvironmentFact {
            identity: machine("service.process"),
            value: FactValue::Pieces(BTreeMap::from([(
                "pid".to_string(),
                FactValue::Number(777.0),
            )])),
            observed: SystemTime::UNIX_EPOCH,
            since: Some(SystemTime::UNIX_EPOCH),
        })),
    };

    let (facts, failures) = ServiceStateFactGatherer {
        saved: &saved,
        runner: &runner,
        current_time: &now,
    }
    .gather();

    assert_eq!(facts, [service_state("never_started")]);
    assert!(failures.is_empty());
    assert!(runner.ran.borrow().is_empty());
}
