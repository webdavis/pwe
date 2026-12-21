use crate::SourceFailure;
use std::time::Duration;

pub trait CommandConversation {
    fn converse(
        &self,
        words: &[&str],
        said: &[&str],
        heard_enough: &dyn Fn(&[String]) -> bool,
        within: Duration,
    ) -> Result<Vec<String>, SourceFailure>;
}
