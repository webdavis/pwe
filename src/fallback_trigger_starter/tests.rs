use super::FallbackTriggerStarter;
use fact_gatherers::FailureLog;
use service::Trigger;
use std::cell::{Cell, RefCell};
use std::error::Error;

struct TriggerStub {
    fires: bool,
}

impl Trigger for TriggerStub {
    fn fired(&self) -> bool {
        self.fires
    }
}

struct LogSpy {
    written: RefCell<Vec<String>>,
}

impl FailureLog for LogSpy {
    fn write(&self, failures: &[Box<dyn Error>]) {
        self.written
            .borrow_mut()
            .extend(failures.iter().map(|failure| failure.to_string()));
    }
}

#[test]
fn start_returns_the_primary_trigger_when_it_starts_and_starts_no_other() {
    let log = LogSpy {
        written: RefCell::new(vec![]),
    };
    let fallbacks = Cell::new(0);
    let sut = FallbackTriggerStarter {
        primary: &|| Ok(Box::new(TriggerStub { fires: true })),
        fallback: &|| {
            fallbacks.set(fallbacks.get() + 1);
            Box::new(TriggerStub { fires: false })
        },
        log: &log,
    };

    let trigger = sut.start();

    assert!(trigger.fired());
    assert_eq!(fallbacks.get(), 0);
    assert_eq!(log.written.into_inner(), Vec::<String>::new());
}
