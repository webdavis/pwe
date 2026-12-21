mod service;
mod warning;

pub use service::{Record, Service, UnreadableRecord, service};
pub use warning::{Warning, service_warning};
