mod support;

use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use support::Scratch;

struct Stopped(Child);

impl Drop for Stopped {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn heard_until(lines: &Receiver<String>, wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let mut heard = vec![];
    while !heard.last().is_some_and(|line: &String| wanted(line)) {
        match lines.recv_timeout(Duration::from_secs(30)) {
            Ok(line) => heard.push(line),
            Err(_) => panic!("never heard the line awaited, only {heard:?}"),
        }
    }
    heard
}

#[test]
fn service_run_says_when_it_records_again_without_failures() {
    let scratch = Scratch::new("service-run");
    let state = scratch.folder.join("state/pwe");
    let journal = state.join("journal");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(&journal, "a file, not a folder").unwrap();
    let mut service = Stopped(
        scratch
            .pwe(&["service", "run"])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let (said, lines) = channel();
    let complaints = BufReader::new(service.0.stderr.take().unwrap());
    std::thread::spawn(move || {
        for line in complaints.lines().map_while(Result::ok) {
            let _ = said.send(line);
        }
    });

    let unreadable = format!("pwe: {}: Not a directory (os error 20)", journal.display());
    let mut heard = heard_until(&lines, |line| line == unreadable);
    std::fs::remove_file(&journal).unwrap();
    heard.extend(heard_until(&lines, |line| {
        line == "pwe: recording again without failures"
    }));
    drop(service);

    let cannot_watch = format!("pwe: cannot watch {}: ", journal.display());
    assert!(
        heard.iter().any(|line| line.starts_with(&cannot_watch)),
        "{heard:?}"
    );
}
