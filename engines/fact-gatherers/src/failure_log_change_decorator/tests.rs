use crate::{FailureLog, FailureLogChangeDecorator};
use std::cell::RefCell;
use std::error::Error;

struct LogSpy {
    written: RefCell<Vec<Vec<String>>>,
}

impl FailureLog for LogSpy {
    fn write(&self, failures: &[Box<dyn Error>]) {
        self.written
            .borrow_mut()
            .push(failures.iter().map(|failure| failure.to_string()).collect());
    }
}

fn written_after(rounds: &[&[&str]]) -> Vec<Vec<String>> {
    let log = LogSpy {
        written: RefCell::new(vec![]),
    };
    let sut = FailureLogChangeDecorator::new(&log);

    for round in rounds {
        let failures: Vec<Box<dyn Error>> = round.iter().map(|message| (*message).into()).collect();
        sut.write(&failures);
    }

    log.written.into_inner()
}

#[test]
fn write_passes_on_failures_it_was_not_handed_the_round_before() {
    let written = written_after(&[&["disk full"]]);

    assert_eq!(written, vec![vec!["disk full"]]);
}

#[test]
fn write_keeps_quiet_while_the_failures_read_the_same_as_the_round_before() {
    let written = written_after(&[&["disk full"], &["disk full"], &["disk full"]]);

    assert_eq!(written, vec![vec!["disk full"]]);
}

#[test]
fn write_passes_on_that_the_failures_have_gone_and_nothing_for_a_first_round_without_any() {
    let written = written_after(&[&[], &["disk full"], &[], &[]]);

    assert_eq!(written, vec![vec!["disk full"], vec![]]);
}
