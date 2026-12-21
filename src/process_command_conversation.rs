#[cfg(test)]
mod tests;

use environment::{CommandConversation, FailureKind, SourceFailure};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

pub struct ProcessCommandConversation;

impl CommandConversation for ProcessCommandConversation {
    fn converse(
        &self,
        words: &[&str],
        said: &[&str],
        heard_enough: &dyn Fn(&[String]) -> bool,
        within: Duration,
    ) -> Result<Vec<String>, SourceFailure> {
        let Some((program, arguments)) = words.split_first() else {
            return Err(unavailable("no command to run".to_string()));
        };
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| unavailable(format!("{program}: {error}")))?;
        let heard = listen(&mut child, said, heard_enough, within);
        let _ = child.kill();
        let _ = child.wait();
        heard.map_err(|message| unavailable(format!("{program}: {message}")))
    }
}

fn listen(
    child: &mut Child,
    said: &[&str],
    heard_enough: &dyn Fn(&[String]) -> bool,
    within: Duration,
) -> Result<Vec<String>, String> {
    let deadline = Instant::now() + within;
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("cannot be talked to".to_string());
    };
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    for line in said {
        writeln!(input, "{line}").map_err(|error| error.to_string())?;
    }
    let mut heard = vec![];
    loop {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) => heard.push(line),
            Err(RecvTimeoutError::Timeout) => return Err(format!("no answer within {within:?}")),
            Err(RecvTimeoutError::Disconnected) => return Err("ended before answering".to_string()),
        }
        if heard_enough(&heard) {
            return Ok(heard);
        }
    }
}

fn unavailable(message: String) -> SourceFailure {
    SourceFailure {
        kind: FailureKind::Unavailable,
        message,
    }
}
