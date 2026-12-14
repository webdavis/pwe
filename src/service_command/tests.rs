use super::ServiceCommand;
use crate::command::{Answer, Command};
use environment::{
    EnvironmentInspector, EnvironmentWatch, Inspection, InspectionFailure, Pause, WatchLog,
};
use std::cell::Cell;
use std::path::Path;

struct InspectorSpy {
    inspections: Cell<u32>,
}

impl EnvironmentInspector for InspectorSpy {
    fn inspect(&self) -> Inspection {
        self.inspections.set(self.inspections.get() + 1);
        Inspection::default()
    }
}

struct StopAtOnce;

impl Pause for StopAtOnce {
    fn wait(&self) -> bool {
        false
    }
}

struct NoLog;

impl WatchLog for NoLog {
    fn record(&self, _failures: &[InspectionFailure]) {}
}

#[test]
fn run_watches_the_environment_until_the_watch_stops() {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
    };
    let watch = EnvironmentWatch {
        inspector: &inspector,
        pause: &StopAtOnce,
        log: &NoLog,
    };
    let sut = ServiceCommand {
        watch: &watch,
        pwe: Some(Path::new("/bin/pwe & co")),
        log: Some(Path::new("/home/me/Library/Logs/pwe-service.log")),
    };

    let answer = sut.run(&["run"]);

    assert_eq!(inspector.inspections.get(), 1);
    assert_eq!(answer, Some(Answer::success(String::new())));
}

#[test]
fn words_service_does_not_have_are_left_to_the_caller() {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
    };
    let watch = EnvironmentWatch {
        inspector: &inspector,
        pause: &StopAtOnce,
        log: &NoLog,
    };
    let sut = ServiceCommand {
        watch: &watch,
        pwe: Some(Path::new("/bin/pwe & co")),
        log: Some(Path::new("/home/me/Library/Logs/pwe-service.log")),
    };

    for words in [&[][..], &["run", "extra"], &["stop"]] {
        assert_eq!(sut.run(words), None, "{words:?}");
    }
    assert_eq!(inspector.inspections.get(), 0);
}

#[test]
fn get_launch_agent_prints_a_launch_agent_that_keeps_this_pwe_recording() {
    let inspector = InspectorSpy {
        inspections: Cell::new(0),
    };
    let watch = EnvironmentWatch {
        inspector: &inspector,
        pause: &StopAtOnce,
        log: &NoLog,
    };
    let sut = ServiceCommand {
        watch: &watch,
        pwe: Some(Path::new("/bin/pwe & co")),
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
    assert_eq!(inspector.inspections.get(), 0);
}
