#[cfg(test)]
mod tests;

use environment::{CommandRunner, SourceFailure};

const NAMES_SESSIONS: &[&str] = &[
    "defaults",
    "read",
    "com.superlogical.rex",
    "rex.agents.names-sessions",
];

pub struct RexSessionStart<'a> {
    pub runner: &'a dyn CommandRunner,
}

impl RexSessionStart<'_> {
    pub fn text(&self, agent: &str) -> Result<String, SourceFailure> {
        let mut words = vec!["rex", "__internal", "session-start", "--agent", agent];
        let setting = self.runner.run(NAMES_SESSIONS);
        match setting.as_deref().map(str::trim) {
            Ok("1") => words.push("--feature-session-naming=true"),
            Ok("0") => words.push("--feature-session-naming=false"),
            _ => {}
        }
        self.runner.run(&words)
    }
}
