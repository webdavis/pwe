use super::ServiceCommand;
use crate::command::{Answer, Command};
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::thread::{self, ThreadId};

#[test]
fn run_runs_each_job_on_a_thread_of_its_own_until_every_job_stops() {
    let ran: Mutex<Vec<ThreadId>> = Mutex::new(vec![]);
    let job = || ran.lock().unwrap().push(thread::current().id());
    let sut = ServiceCommand {
        jobs: &[&job, &job],
        pwe: Ok(Path::new("/bin/pwe & co")),
        log: None,
    };

    let answer = sut.run(&["run"]);

    let ran = ran.into_inner().unwrap();
    assert_eq!(ran.len(), 2);
    assert_ne!(ran[0], ran[1]);
    assert!(!ran.contains(&thread::current().id()));
    assert_eq!(answer, Some(Answer::success(String::new())));
}

#[test]
fn words_service_does_not_have_are_left_to_the_caller() {
    let ran = Mutex::new(0);
    let job = || *ran.lock().unwrap() += 1;
    let sut = ServiceCommand {
        jobs: &[&job],
        pwe: Ok(Path::new("/bin/pwe & co")),
        log: Some(Path::new("/home/me/Library/Logs/pwe-service.log")),
    };

    for words in [&[][..], &["run", "extra"], &["stop"]] {
        assert_eq!(sut.run(words), None, "{words:?}");
    }
    assert_eq!(*ran.lock().unwrap(), 0);
}

#[test]
fn get_launch_agent_prints_a_launch_agent_that_keeps_this_pwe_recording() {
    let ran = Mutex::new(0);
    let job = || *ran.lock().unwrap() += 1;
    let sut = ServiceCommand {
        jobs: &[&job],
        pwe: Ok(Path::new("/bin/pwe & co")),
        log: Some(Path::new("/home/me/Library/Logs/pwe-service.log")),
    };

    let answer = sut.run(&["get", "launch-agent"]).unwrap();

    assert_eq!(
        answer.output,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>dev.pwe.service</string>
    <key>ProgramArguments</key>
    <array>
        <string>/bin/pwe &amp; co</string>
        <string>service</string>
        <string>run</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardErrorPath</key>
    <string>/home/me/Library/Logs/pwe-service.log</string>
</dict>
</plist>
"#
    );
    assert_eq!(answer.exit_code, 0);
    assert_eq!(*ran.lock().unwrap(), 0);
}

#[test]
fn get_launch_agent_says_why_it_cannot_tell_where_pwe_is_installed() {
    let why = io::Error::other("no such file or directory");
    let sut = ServiceCommand {
        jobs: &[],
        pwe: Err(&why),
        log: Some(Path::new("/home/me/Library/Logs/pwe-service.log")),
    };

    let answer = sut.run(&["get", "launch-agent"]);

    assert_eq!(
        answer,
        Some(Answer::runtime_failure(
            "pwe: cannot tell where it is installed: no such file or directory\n".to_string()
        ))
    );
}

#[test]
fn get_launch_agent_fails_when_there_is_no_folder_for_its_log() {
    let sut = ServiceCommand {
        jobs: &[],
        pwe: Ok(Path::new("/bin/pwe")),
        log: None,
    };

    let answer = sut.run(&["get", "launch-agent"]);

    assert_eq!(
        answer,
        Some(Answer::runtime_failure(
            "pwe: cannot tell where it is installed\n".to_string()
        ))
    );
}
