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
        let naming = self.runner.run(NAMES_SESSIONS)?.trim() == "1";
        let naming = format!("--feature-session-naming={naming}");
        self.runner.run(&[
            "rex",
            "__internal",
            "session-start",
            "--agent",
            agent,
            &naming,
        ])
    }
}
