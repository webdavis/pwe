#[cfg(test)]
mod tests;

use environment::CommandRunner;
use std::process::Command;

pub struct ProcessCommandRunner;

impl CommandRunner for ProcessCommandRunner {
    fn run(&self, words: &[&str]) -> Result<String, String> {
        let Some((program, arguments)) = words.split_first() else {
            return Err("no command to run".to_string());
        };
        match Command::new(program).args(arguments).output() {
            Ok(output) => answer(
                program,
                output.status.success(),
                &output.stdout,
                &output.stderr,
            ),
            Err(error) => Err(format!("{program}: {error}")),
        }
    }
}

fn answer(
    _program: &str,
    _succeeded: bool,
    printed: &[u8],
    _complaint: &[u8],
) -> Result<String, String> {
    Ok(String::from_utf8_lossy(printed).into_owned())
}
