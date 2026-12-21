use crate::{Service, Warning, service_warning};

#[test]
fn a_service_that_never_ran_is_warned_of() {
    assert_eq!(
        service_warning(Service::NeverRan),
        Some(Warning::ServiceNeverRan)
    );
}

#[test]
fn a_stopped_service_is_warned_of_as_not_running() {
    assert_eq!(
        service_warning(Service::Stopped),
        Some(Warning::ServiceNotRunning)
    );
}

#[test]
fn a_running_service_is_not_warned_of() {
    assert_eq!(service_warning(Service::Running), None);
}
