use super::SessionProcessFactGatherer;
use environment::{
    CommandRunner, EnvironmentFact, EnvironmentInspector, ExternalEnvironmentInspector,
    FactIdentity, FactValue, FailureKind, InspectionFailure, SourceFailure, Subject,
};
use environment_fact_mappers::process_state_fact_mapper::ProcessStateEnvironmentFactMapper;
use fact_gatherers::{EnvironmentInspectorFactGathererAdapter, FactGatherer};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const LISTING: &str = "  361 Thu Apr  1 07:48:40 1976    \n 4242 Fri Dec 18 07:30:51 2026    \n";

struct RunnerSpy {
    ran: RefCell<Vec<Vec<String>>>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        self.ran
            .borrow_mut()
            .push(words.iter().map(|word| word.to_string()).collect());
        Ok(LISTING.to_string())
    }
}

fn runner() -> RunnerSpy {
    RunnerSpy {
        ran: RefCell::new(vec![]),
    }
}

struct SavedStub(Result<Vec<EnvironmentFact>, InspectionFailure>);

impl EnvironmentInspector for SavedStub {
    fn inspect(&self) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.0.clone()
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000)
}

fn session(id: &str) -> Subject {
    Subject::Session {
        harness: "omp".to_string(),
        session: id.to_string(),
    }
}

fn fact(id: &str, key: &str, value: FactValue) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: session(id),
            key: key.to_string(),
        },
        value,
        observed: SystemTime::UNIX_EPOCH,
        since: Some(SystemTime::UNIX_EPOCH),
    }
}

fn text(value: &str) -> FactValue {
    FactValue::Text(value.to_string())
}

fn live_with_process(id: &str, pid: f64, started: &str) -> Vec<EnvironmentFact> {
    vec![
        fact(id, "session.state", text("live")),
        fact(
            id,
            "session.process",
            FactValue::Pieces(BTreeMap::from([
                ("pid".to_string(), FactValue::Number(pid)),
                ("started".to_string(), text(started)),
            ])),
        ),
    ]
}

fn process_state(id: &str, state: &str) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: session(id),
            key: "session.process_state".to_string(),
        },
        value: text(state),
        observed: now(),
        since: None,
    }
}

fn gathered(
    saved: &dyn EnvironmentInspector,
    runner: &RunnerSpy,
) -> (Vec<EnvironmentFact>, Vec<String>) {
    let (client, processes) = ProcessStateEnvironmentFactMapper::with_client(runner);
    let inspector = ExternalEnvironmentInspector {
        client: &client,
        mapper: &processes,
        current_time: &now,
    };
    let check = EnvironmentInspectorFactGathererAdapter {
        inspector: &inspector,
    };
    let (facts, failures) = SessionProcessFactGatherer {
        saved,
        processes: &processes,
        check: &check,
    }
    .gather();
    (
        facts,
        failures.iter().map(|failure| failure.to_string()).collect(),
    )
}

fn gather(saved: Vec<EnvironmentFact>, runner: &RunnerSpy) -> Vec<EnvironmentFact> {
    let saved = SavedStub(Ok(saved));
    let (facts, failures) = gathered(&saved, runner);
    assert!(failures.is_empty());
    facts
}

#[test]
fn gathers_whether_the_process_of_each_live_session_that_reported_one_still_runs() {
    let runner = runner();
    let saved = [
        live_with_process("01a2", 4242.0, "Fri Dec 18 07:30:51 2026"),
        live_with_process("01b7", 5151.0, "Fri Dec 18 07:30:51 2026"),
    ]
    .concat();

    assert_eq!(
        gather(saved, &runner),
        [
            process_state("01a2", "running"),
            process_state("01b7", "gone")
        ]
    );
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
fn runs_nothing_when_no_session_reported_a_process() {
    let runner = runner();

    assert_eq!(
        gather(vec![fact("01a2", "session.state", text("live"))], &runner),
        []
    );
    assert!(runner.ran.borrow().is_empty());
}

#[test]
fn leaves_out_sessions_already_ended_or_whose_process_is_already_gone() {
    let runner = runner();
    let started = "Fri Dec 18 07:30:51 2026";
    let saved = [
        live_with_process("01a2", 4242.0, started),
        vec![
            fact("01b7", "session.state", text("ended")),
            live_with_process("01b7", 4242.0, started).remove(1),
        ],
        live_with_process("01c3", 4242.0, started),
        vec![fact("01c3", "session.process_state", text("gone"))],
    ]
    .concat();

    assert_eq!(gather(saved, &runner), [process_state("01a2", "running")]);
}

#[test]
fn a_failure_to_read_the_saved_facts_is_its_one_failure_and_runs_nothing() {
    let runner = runner();
    let saved = SavedStub(Err(InspectionFailure {
        identity: None,
        kind: FailureKind::Unavailable,
        message: "saved facts: disk full".to_string(),
    }));

    let (facts, failures) = gathered(&saved, &runner);

    assert!(facts.is_empty());
    assert_eq!(failures, ["saved facts: disk full"]);
    assert!(runner.ran.borrow().is_empty());
}

#[test]
fn a_reported_process_it_cannot_understand_is_a_failure_naming_its_session_and_the_others_are_checked()
 {
    let runner = runner();
    let saved = [
        live_with_process("01a2", 4242.0, "Fri Dec 18 07:30:51 2026"),
        vec![
            fact("01b7", "session.state", text("live")),
            fact("01b7", "session.process", text("4242")),
        ],
    ]
    .concat();
    let saved = SavedStub(Ok(saved));

    let (facts, failures) = gathered(&saved, &runner);

    assert_eq!(facts, [process_state("01a2", "running")]);
    assert_eq!(
        failures,
        ["session.process: omp session 01b7: unreadable value"]
    );
}
