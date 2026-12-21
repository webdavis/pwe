use super::RexSessionStart;
use environment::{CommandRunner, FailureKind, SourceFailure};
use std::cell::RefCell;
use std::ffi::OsStr;

struct RunnerSpy {
    runs: RefCell<Vec<Vec<String>>>,
    setting: Result<String, SourceFailure>,
    rex: Result<String, SourceFailure>,
}

impl CommandRunner for RunnerSpy {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        self.runs
            .borrow_mut()
            .push(words.iter().map(|word| word.to_string()).collect());
        if words[0] == "defaults" {
            self.setting.clone()
        } else {
            self.rex.clone()
        }
    }
}

fn settings(held: &str) -> String {
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<plist version=\"1.0\">\n",
            "<dict>\n",
            "\t<key>rex.window.width</key>\n",
            "\t<integer>800</integer>\n",
            "{}",
            "</dict>\n",
            "</plist>\n"
        ),
        held
    )
}

fn naming(value: &str) -> String {
    settings(&format!(
        "\t<key>rex.agents.names-sessions</key>\n\t{value}\n"
    ))
}

fn runner(value: &str, rex: &str) -> RunnerSpy {
    RunnerSpy {
        runs: RefCell::new(vec![]),
        setting: Ok(naming(value)),
        rex: Ok(rex.to_string()),
    }
}

fn make_sut(runner: &RunnerSpy) -> RexSessionStart<'_> {
    RexSessionStart {
        runner,
        block: Some(OsStr::new("block:01a2")),
        bin_dir: None,
    }
}

#[test]
fn asks_rex_for_the_agents_text_with_session_naming_on() {
    let runner = runner("<true/>", "You are in Rex.\n");
    let sut = make_sut(&runner);

    let text = sut.text("omp");

    assert_eq!(text, Ok("You are in Rex.\n".to_string()));
    assert_eq!(
        *runner.runs.borrow(),
        vec![
            vec!["defaults", "export", "com.superlogical.rex", "-"],
            vec![
                "rex",
                "__internal",
                "session-start",
                "--agent",
                "omp",
                "--feature-session-naming=true"
            ],
        ]
    );
}

fn rex_run(runner: &RunnerSpy) -> Vec<String> {
    runner.runs.borrow().last().unwrap().clone()
}

#[test]
fn asks_rex_with_session_naming_off_when_the_rex_app_has_it_off() {
    let runner = runner("<false/>", "You are in Rex.\n");
    let sut = make_sut(&runner);

    let _ = sut.text("omp");

    assert_eq!(
        rex_run(&runner).last().unwrap(),
        "--feature-session-naming=false"
    );
}

#[test]
fn leaves_session_naming_to_rex_when_the_rex_app_setting_cannot_be_read() {
    for setting in [Ok(settings("")), Ok(naming("<string>maybe</string>"))] {
        let runner = RunnerSpy {
            setting,
            ..runner("", "You are in Rex.\n")
        };
        let sut = make_sut(&runner);

        let text = sut.text("omp");

        assert_eq!(text, Ok("You are in Rex.\n".to_string()));
        assert_eq!(
            rex_run(&runner),
            vec!["rex", "__internal", "session-start", "--agent", "omp"]
        );
    }
}

#[test]
fn a_rex_app_setting_defaults_cannot_read_is_a_failure_saying_why_and_runs_no_rex() {
    let runner = RunnerSpy {
        setting: Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "defaults: No such file or directory (os error 2)".to_string(),
        }),
        ..runner("", "You are in Rex.\n")
    };
    let sut = make_sut(&runner);

    let text = sut.text("omp");

    assert_eq!(
        text,
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: concat!(
                "the Rex app's session naming setting cannot be read: ",
                "defaults: No such file or directory (os error 2)"
            )
            .to_string(),
        })
    );
    assert_eq!(runner.runs.borrow().len(), 1);
}

#[test]
fn runs_the_rex_in_rex_bin_dir() {
    let runner = runner("<true/>", "You are in Rex.\n");
    let sut = RexSessionStart {
        bin_dir: Some(OsStr::new("/Applications/Rex/bin")),
        ..make_sut(&runner)
    };

    let _ = sut.text("omp");

    assert_eq!(rex_run(&runner)[0], "/Applications/Rex/bin/rex");
}

#[cfg(unix)]
#[test]
fn fails_unavailable_without_running_rex_when_rex_bin_dir_is_not_text() {
    use std::os::unix::ffi::OsStrExt;

    let runner = runner("<true/>", "You are in Rex.\n");
    let sut = RexSessionStart {
        bin_dir: Some(OsStr::from_bytes(b"/Rex/\xffbin")),
        ..make_sut(&runner)
    };

    let failure = sut.text("omp").unwrap_err();

    assert_eq!(failure.kind, FailureKind::Unavailable);
    assert!(failure.message.contains("REX_BIN_DIR"), "{failure:?}");
    assert_eq!(runner.runs.borrow().len(), 0);
}

#[test]
fn outside_rex_gives_no_text_and_runs_nothing() {
    for block in [None, Some(OsStr::new(""))] {
        let runner = runner("<true/>", "You are in Rex.\n");
        let sut = RexSessionStart {
            block,
            ..make_sut(&runner)
        };

        let text = sut.text("omp");

        assert_eq!(text, Ok(String::new()));
        assert_eq!(runner.runs.borrow().len(), 0);
    }
}

#[test]
fn rex_that_fails_gives_its_failure() {
    let refused = SourceFailure {
        kind: FailureKind::Refused,
        message: "rex: no server".to_string(),
    };
    let runner = RunnerSpy {
        rex: Err(refused.clone()),
        ..runner("<true/>", "")
    };
    let sut = make_sut(&runner);

    assert_eq!(sut.text("omp"), Err(refused));
}

#[test]
fn rex_that_prints_nothing_but_blanks_is_unreadable() {
    let runner = runner("<true/>", " \n\t\n");
    let sut = make_sut(&runner);

    let failure = sut.text("omp").unwrap_err();

    assert_eq!(failure.kind, FailureKind::Unreadable);
    assert!(
        failure.message.contains("no session-start text"),
        "{failure:?}"
    );
}
