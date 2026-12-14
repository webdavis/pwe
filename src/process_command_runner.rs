#[cfg(test)]
mod tests;

use environment::{CommandRunner, FailureKind, SourceFailure};
use std::process::Command;

pub struct ProcessCommandRunner;

impl CommandRunner for ProcessCommandRunner {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        let Some((program, arguments)) = words.split_first() else {
            return Err(unavailable("no command to run".to_string()));
        };
        match Command::new(program).args(arguments).output() {
            Ok(output) => answer(
                program,
                output.status.success(),
                &output.stdout,
                &output.stderr,
            ),
            Err(error) => Err(unavailable(format!("{program}: {error}"))),
        }
    }
}

fn unavailable(message: String) -> SourceFailure {
    SourceFailure {
        kind: FailureKind::Unavailable,
        message,
    }
}

fn answer(
    program: &str,
    succeeded: bool,
    printed: &[u8],
    complaint: &[u8],
) -> Result<String, SourceFailure> {
    if succeeded {
        Ok(String::from_utf8_lossy(printed).into_owned())
    } else {
        Err(SourceFailure {
            kind: FailureKind::Refused,
            message: format!("{program}: {}", String::from_utf8_lossy(complaint).trim()),
        })
    }
}
