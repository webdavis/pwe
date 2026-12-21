use crate::{FactGatherer, FactGathererLogDecorator, FailureLog};
use environment::{EnvironmentFact, FactIdentity, FactValue, Subject};
use std::cell::RefCell;
use std::error::Error;
use std::time::SystemTime;

struct GathererStub {
    failing: Vec<&'static str>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            vec![fact()],
            self.failing
                .iter()
                .map(|message| (*message).into())
                .collect(),
        )
    }
}

struct LogSpy {
    written: RefCell<Vec<Vec<String>>>,
}

impl FailureLog for LogSpy {
    fn write(&self, failures: &[Box<dyn Error>]) {
        self.written.borrow_mut().push(messages(failures));
    }
}

fn fact() -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: "machine.load".to_string(),
        },
        value: FactValue::Text("value".to_string()),
        observed: SystemTime::UNIX_EPOCH,
        since: None,
    }
}

fn messages(failures: &[Box<dyn Error>]) -> Vec<String> {
    failures.iter().map(|failure| failure.to_string()).collect()
}

#[test]
fn gather_writes_the_failures_of_each_round_to_its_log_and_returns_what_was_gathered() {
    let gatherer = GathererStub {
        failing: vec!["no network", "disk full"],
    };
    let log = LogSpy {
        written: RefCell::new(vec![]),
    };
    let sut = FactGathererLogDecorator {
        gatherer: &gatherer,
        log: &log,
    };

    let (facts, failures) = sut.gather();
    sut.gather();

    assert_eq!(facts, vec![fact()]);
    assert_eq!(messages(&failures), vec!["no network", "disk full"]);
    assert_eq!(
        log.written.into_inner(),
        vec![
            vec!["no network", "disk full"],
            vec!["no network", "disk full"]
        ]
    );
}
