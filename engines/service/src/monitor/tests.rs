use super::{EnvironmentMonitor, InspectionFailureLog, InspectionTrigger};
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::cell::{Cell, RefCell};
use std::error::Error;

struct GathererSpy {
    rounds: Cell<usize>,
    failing: Vec<Vec<&'static str>>,
}

impl FactGatherer for GathererSpy {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let round = self.rounds.get();
        self.rounds.set(round + 1);
        let failures = self
            .failing
            .get(round)
            .into_iter()
            .flatten()
            .map(|message| (*message).into())
            .collect();
        (vec![], failures)
    }
}

struct InspectionTriggerFake {
    waits_left: Cell<usize>,
}

impl InspectionTrigger for InspectionTriggerFake {
    fn wait(&self) -> bool {
        let left = self.waits_left.get();
        self.waits_left.set(left.saturating_sub(1));
        left > 0
    }
}

struct LogSpy {
    recorded: RefCell<Vec<Vec<String>>>,
}

impl InspectionFailureLog for LogSpy {
    fn record(&self, failures: &[Box<dyn Error>]) {
        self.recorded
            .borrow_mut()
            .push(failures.iter().map(|failure| failure.to_string()).collect());
    }
}

fn run(failing: Vec<Vec<&'static str>>, waits: usize) -> (usize, Vec<Vec<String>>) {
    let gatherer = GathererSpy {
        rounds: Cell::new(0),
        failing,
    };
    let trigger = InspectionTriggerFake {
        waits_left: Cell::new(waits),
    };
    let log = LogSpy {
        recorded: RefCell::new(vec![]),
    };
    let sut = EnvironmentMonitor {
        gatherer: &gatherer,
        trigger: &trigger,
        log: &log,
    };

    sut.run();

    (gatherer.rounds.get(), log.recorded.into_inner())
}

#[test]
fn run_gathers_once_and_again_after_each_trigger_until_the_trigger_says_stop() {
    let (rounds, _) = run(vec![], 2);

    assert_eq!(rounds, 3);
}

#[test]
fn run_records_the_failures_of_a_round_only_when_they_differ_from_the_round_before() {
    let (_, recorded) = run(
        vec![vec![], vec!["disk full"], vec!["disk full"], vec![], vec![]],
        4,
    );

    assert_eq!(recorded, vec![vec!["disk full".to_string()], vec![]]);
}
