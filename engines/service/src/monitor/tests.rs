use super::{EnvironmentMonitor, Trigger};
use environment::EnvironmentFact;
use fact_gatherers::FactGatherer;
use std::cell::Cell;
use std::error::Error;

struct GathererSpy {
    rounds: Cell<usize>,
}

impl FactGatherer for GathererSpy {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        self.rounds.set(self.rounds.get() + 1);
        (vec![], vec![])
    }
}

struct TriggerFake {
    firings_left: Cell<usize>,
}

impl Trigger for TriggerFake {
    fn fired(&self) -> bool {
        let left = self.firings_left.get();
        self.firings_left.set(left.saturating_sub(1));
        left > 0
    }
}

#[test]
fn run_gathers_once_and_again_after_each_trigger_until_the_trigger_says_stop() {
    let gatherer = GathererSpy {
        rounds: Cell::new(0),
    };
    let trigger = TriggerFake {
        firings_left: Cell::new(2),
    };
    let sut = EnvironmentMonitor {
        gatherer: &gatherer,
        trigger: &trigger,
    };

    sut.run();

    assert_eq!(gatherer.rounds.get(), 3);
}
