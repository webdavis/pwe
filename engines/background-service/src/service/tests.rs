use crate::{Record, Service, service};

#[test]
fn a_service_with_no_record_never_ran() {
    assert_eq!(service(Record::Missing), Service::NeverRan);
}
