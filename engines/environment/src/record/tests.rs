use crate::SaveFailure;
use std::error::Error;

#[test]
fn a_save_failure_reads_as_not_saved_and_why() {
    let sut: Box<dyn Error> = Box::new(SaveFailure {
        message: "disk full".to_string(),
    });

    assert_eq!(sut.to_string(), "not saved: disk full");
}
