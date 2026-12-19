use super::{EnvironmentWatch, Pause, WatchLog};
use environment::{EnvironmentInspector, FailureKind, Inspection, InspectionFailure};
use std::cell::{Cell, RefCell};

struct InspectorSpy {
    inspections: Cell<usize>,
    failing: Vec<Vec<&'static str>>,
}

impl EnvironmentInspector for InspectorSpy {
    fn inspect(&self) -> Inspection {
        let round = self.inspections.get();
        self.inspections.set(round + 1);
        Inspection {
            facts: vec![],
            failures: self
                .failing
                .get(round)
                .into_iter()
                .flatten()
                .map(|message| failure(message))
                .collect(),
        }
    }
}

struct PauseFake {
    waits_left: Cell<usize>,
}

impl Pause for PauseFake {
    fn wait(&self) -> bool {
        let left = self.waits_left.get();
        self.waits_left.set(left.saturating_sub(1));
        left > 0
    }
}

struct LogSpy {
    recorded: RefCell<Vec<Vec<InspectionFailure>>>,
}

impl WatchLog for LogSpy {
    fn record(&self, failures: &[InspectionFailure]) {
        self.recorded.borrow_mut().push(failures.to_vec());
    }
}

fn failure(message: &str) -> InspectionFailure {
    InspectionFailure {
        identity: None,
        kind: FailureKind::Unavailable,
        message: message.to_string(),
    }
}

fn run(failing: Vec<Vec<&'static str>>, waits: usize) -> (usize, Vec<Vec<InspectionFailure>>) {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
        failing,
    };
    let pause = PauseFake {
        waits_left: Cell::new(waits),
    };
    let log = LogSpy {
        recorded: RefCell::new(vec![]),
    };
    let sut = EnvironmentWatch {
        inspector: &inspector,
        pause: &pause,
        log: &log,
    };

    sut.run();

    (inspector.inspections.get(), log.recorded.into_inner())
}

#[test]
fn run_inspects_once_and_again_after_each_pause_until_the_pause_says_stop() {
    let (inspections, _) = run(vec![], 2);

    assert_eq!(inspections, 3);
}

#[test]
fn run_records_the_failures_of_a_round_only_when_they_differ_from_the_round_before() {
    let (_, recorded) = run(
        vec![vec![], vec!["disk full"], vec!["disk full"], vec![], vec![]],
        4,
    );

    assert_eq!(recorded, vec![vec![failure("disk full")], vec![]]);
}
