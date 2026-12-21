#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::printable::printable;
use crate::rex_config::RexConfig;
use environment::SourceFailure;
use std::io;
use std::path::Path;

const USAGE: &str = "  pwe rex get loader   Print the Lua to save beside Rex's init.lua
  pwe rex get config   Print the Lua that loader runs each time Rex loads its config
  pwe rex session-start --agent <harness>
                       Print the text Rex wants added to the agent's system prompt
";

const EXAMPLES: &str = "  pwe rex get loader > ~/.config/rex/pwe.lua
  echo 'require(\"pwe\").setup()' >> ~/.config/rex/init.lua
  pwe rex get config | less
  pwe rex session-start --agent omp
";

pub struct RexCommand<'a> {
    pub config: &'a dyn RexConfig,
    pub pwe: Result<&'a Path, &'a io::Error>,
    pub session_start: &'a dyn Fn(&str) -> Result<String, SourceFailure>,
}

impl Command for RexCommand<'_> {
    fn noun(&self) -> &'static str {
        "rex"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        match words {
            ["get", "loader"] => Some(self.for_installed(|pwe| self.config.loader(pwe))),
            ["get", "config"] => Some(self.for_installed(|pwe| self.config.config(pwe))),
            ["session-start", "--agent", agent] => Some(match (self.session_start)(agent) {
                Ok(text) => Answer::success(text),
                Err(failure) => {
                    Answer::runtime_failure(format!("pwe: {}\n", printable(&failure.message)))
                }
            }),
            _ => None,
        }
    }
}

impl RexCommand<'_> {
    fn for_installed(&self, lua: impl Fn(&str) -> String) -> Answer {
        match self.pwe {
            Err(why) => {
                Answer::runtime_failure(format!("pwe: cannot tell where it is installed: {why}\n"))
            }
            Ok(pwe) => pwe
                .to_str()
                .map(|pwe| Answer::success(lua(pwe)))
                .unwrap_or_else(|| {
                    Answer::runtime_failure("pwe: cannot tell where it is installed\n".to_string())
                }),
        }
    }
}
