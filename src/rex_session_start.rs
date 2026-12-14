#[cfg(test)]
mod tests;

use environment::{CommandRunner, FailureKind, SourceFailure};
use std::ffi::OsStr;
use std::path::Path;

const NAMES_SESSIONS: &[&str] = &[
    "defaults",
    "read",
    "com.superlogical.rex",
    "rex.agents.names-sessions",
];

pub struct RexSessionStart<'a> {
    pub runner: &'a dyn CommandRunner,
    pub block: Option<&'a OsStr>,
    pub bin_dir: Option<&'a OsStr>,
}

impl RexSessionStart<'_> {
    pub fn text(&self, agent: &str) -> Result<String, SourceFailure> {
        if self.block.is_none_or(OsStr::is_empty) {
            return Ok(String::new());
        }
        let rex = self.bin_dir.map(|bin_dir| Path::new(bin_dir).join("rex"));
        let rex = match &rex {
            Some(rex) => rex.to_str().ok_or_else(|| SourceFailure {
                kind: FailureKind::Unavailable,
                message: format!("REX_BIN_DIR is not text: {}", rex.display()),
            })?,
            None => "rex",
        };
        let mut words = vec![rex, "__internal", "session-start", "--agent", agent];
        let setting = self.runner.run(NAMES_SESSIONS);
        match setting.as_deref().map(str::trim) {
            Ok("1") => words.push("--feature-session-naming=true"),
            Ok("0") => words.push("--feature-session-naming=false"),
            _ => {}
        }
        let text = self.runner.run(&words)?;
        if text.trim().is_empty() {
            return Err(SourceFailure {
                kind: FailureKind::Unreadable,
                message: format!("{rex} printed no session-start text"),
            });
        }
        Ok(text)
    }
}
