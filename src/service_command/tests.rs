use super::ServiceCommand;
use crate::command::{Answer, Command};
use environment::{
    EnvironmentInspector, EnvironmentWatch, Inspection, InspectionFailure, Pause, WatchLog,
};
use std::cell::Cell;

struct InspectorSpy {
    inspections: Cell<u32>,
}

impl EnvironmentInspector for InspectorSpy {
    fn inspect(&self) -> Inspection {
        self.inspections.set(self.inspections.get() + 1);
        Inspection::default()
    }
}

struct StopAtOnce;

impl Pause for StopAtOnce {
    fn wait(&self) -> bool {
        false
    }
}

struct NoLog;

impl WatchLog for NoLog {
    fn record(&self, _failures: &[InspectionFailure]) {}
}

#[test]
fn run_watches_the_environment_until_the_watch_stops() {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
    };
    let watch = EnvironmentWatch {
        inspector: &inspector,
        pause: &StopAtOnce,
        log: &NoLog,
    };
    let sut = ServiceCommand { watch: &watch };

    let answer = sut.run(&["run"]);

    assert_eq!(inspector.inspections.get(), 1);
    assert_eq!(answer, Some(Answer::success(String::new())));
}

#[test]
fn words_service_does_not_have_are_left_to_the_caller() {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
    };
    let watch = EnvironmentWatch {
        inspector: &inspector,
        pause: &StopAtOnce,
        log: &NoLog,
    };
    let sut = ServiceCommand { watch: &watch };

    for words in [&[][..], &["run", "extra"], &["stop"]] {
        assert_eq!(sut.run(words), None, "{words:?}");
    }
    assert_eq!(inspector.inspections.get(), 0);
}
