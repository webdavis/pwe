use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactCachePolicy {
    pub max_age: Duration,
}
