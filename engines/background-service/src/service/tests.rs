use crate::{Record, Service, service};

#[test]
fn a_service_with_no_record_never_ran() {
    assert_eq!(service(Record::Missing), Service::NeverRan);
}

#[test]
fn a_service_whose_recorded_process_runs_is_running() {
    assert_eq!(service(Record::Kept { running: true }), Service::Running);
}

#[test]
fn a_service_whose_recorded_process_is_gone_is_stopped() {
    assert_eq!(service(Record::Kept { running: false }), Service::Stopped);
}
