#[cfg(test)]
mod tests;

use crate::Service;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    ServiceNeverRan,
}

pub fn service_warning(service: Service) -> Option<Warning> {
    match service {
        Service::NeverRan => Some(Warning::ServiceNeverRan),
        _ => None,
    }
}
