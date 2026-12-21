#[cfg(test)]
mod tests;

use fact_gatherers::FailureLog;
use service::Trigger;
use std::error::Error;

pub struct FallbackTriggerStarter<'a> {
    pub primary: &'a dyn Fn() -> Result<Box<dyn Trigger>, Box<dyn Error>>,
    pub fallback: &'a dyn Fn() -> Box<dyn Trigger>,
    pub log: &'a dyn FailureLog,
}

impl FallbackTriggerStarter<'_> {
    pub fn start(&self) -> Box<dyn Trigger> {
        (self.primary)().unwrap_or_else(|failure| {
            self.log.write(&[failure]);
            (self.fallback)()
        })
    }
}
