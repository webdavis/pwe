use crate::{Service, Warning, service_warning};

#[test]
fn a_service_that_never_ran_is_warned_of() {
    assert_eq!(
        service_warning(Service::NeverRan),
        Some(Warning::ServiceNeverRan)
    );
}
