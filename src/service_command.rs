#[cfg(test)]
mod tests;

use crate::command::{Answer, Command};
use crate::installed::installed;
use std::io;
use std::path::Path;

const USAGE: &str = "  pwe service run      Record what your agents report, until stopped
  pwe service get launch-agent
                       Print the launch agent that keeps pwe service run going
";

const EXAMPLES: &str =
    "  pwe service get launch-agent > ~/Library/LaunchAgents/dev.pwe.service.plist
  launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/dev.pwe.service.plist
";

pub struct ServiceCommand<'a> {
    pub jobs: &'a [&'a (dyn Fn() + Sync)],
    pub pwe: Result<&'a Path, &'a io::Error>,
    pub log: Option<&'a Path>,
}

impl Command for ServiceCommand<'_> {
    fn noun(&self) -> &'static str {
        "service"
    }

    fn usage(&self) -> &'static str {
        USAGE
    }

    fn examples(&self) -> &'static str {
        EXAMPLES
    }

    fn run(&self, words: &[&str]) -> Option<Answer> {
        match words {
            ["run"] => {
                std::thread::scope(|scope| {
                    for job in self.jobs {
                        scope.spawn(job);
                    }
                });
                Some(Answer::success(String::new()))
            }
            ["get", "launch-agent"] => Some(
                installed(self.pwe)
                    .and_then(|pwe| {
                        self.log
                            .and_then(Path::to_str)
                            .map(|log| launch_agent(pwe, log))
                            .ok_or_else(|| "pwe: cannot tell where it is installed\n".to_string())
                    })
                    .map_or_else(Answer::runtime_failure, Answer::success),
            ),
            _ => None,
        }
    }
}

fn launch_agent(pwe: &str, log: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>dev.pwe.service</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>service</string>
        <string>run</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardErrorPath</key>
    <string>{}</string>
</dict>
</plist>
"#,
        xml(pwe),
        xml(log)
    )
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
