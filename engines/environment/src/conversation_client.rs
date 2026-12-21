#[cfg(test)]
mod tests;

use crate::{CommandConversation, EnvironmentClient, SourceFailure};
use std::time::Duration;

pub struct ConversationEnvironmentClient<'a> {
    pub conversation: &'a dyn CommandConversation,
    pub command: &'a [&'a str],
    pub said: &'a [&'a str],
    pub heard_enough: &'a dyn Fn(&[String]) -> bool,
    pub within: Duration,
}

impl EnvironmentClient for ConversationEnvironmentClient<'_> {
    fn fetch(&self) -> Result<String, SourceFailure> {
        self.conversation
            .converse(self.command, self.said, self.heard_enough, self.within)
            .map(|heard| heard.join("\n"))
    }
}
