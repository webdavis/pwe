use super::RexCommand;
use crate::command::{Answer, Command};
use crate::rex_config::RexConfig;
use environment::{FailureKind, SourceFailure};
use std::io;
use std::path::Path;

struct FakeConfig;

impl RexConfig for FakeConfig {
    fn loader(&self, pwe: &str) -> String {
        format!("loader for {pwe}")
    }

    fn config(&self, pwe: &str) -> String {
        format!("the config for {pwe}")
    }
}

fn no_session_start(_agent: &str) -> Result<String, SourceFailure> {
    Ok(String::new())
}

fn rex<'a>(pwe: Result<&'a Path, &'a io::Error>) -> RexCommand<'a> {
    RexCommand {
        config: &FakeConfig,
        pwe,
        session_start: &no_session_start,
    }
}

fn installed() -> Result<&'static Path, &'static io::Error> {
    Ok(Path::new("/bin/pwe"))
}

#[test]
fn get_loader_prints_the_loader_for_this_pwe() {
    assert_eq!(
        rex(installed()).run(&["get", "loader"]),
        Some(Answer::success("loader for /bin/pwe".to_string()))
    );
}

#[test]
fn get_loader_says_why_it_cannot_tell_where_pwe_is_installed() {
    let why = io::Error::other("no such file or directory");

    let answer = rex(Err(&why)).run(&["get", "loader"]);

    assert_eq!(
        answer,
        Some(Answer::runtime_failure(
            "pwe: cannot tell where it is installed: no such file or directory\n".to_string()
        ))
    );
}

#[cfg(unix)]
#[test]
fn get_loader_fails_at_run_time_when_its_path_is_not_text() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let path = Path::new(OsStr::from_bytes(b"/bin/\xffpwe"));
    let answer = rex(Ok(path)).run(&["get", "loader"]).unwrap();
    assert_eq!(answer.exit_code, 1);
}

#[test]
fn get_config_prints_the_config_for_where_pwe_is() {
    assert_eq!(
        rex(installed()).run(&["get", "config"]),
        Some(Answer::success("the config for /bin/pwe".to_string()))
    );
}

#[test]
fn get_config_without_knowing_where_pwe_is_fails_and_prints_no_config() {
    let why = io::Error::other("no such file or directory");
    let answer = rex(Err(&why)).run(&["get", "config"]).unwrap();
    assert_eq!(
        (answer.output.as_str(), answer.exit_code),
        ("", 1),
        "{answer:?}"
    );
}

#[test]
fn words_rex_does_not_have_are_left_to_the_caller() {
    for words in [
        &[][..],
        &["get"],
        &["get", "keys"],
        &["get", "loader", "extra"],
        &["session-start"],
        &["session-start", "--agent"],
        &["session-start", "omp"],
    ] {
        assert_eq!(rex(installed()).run(words), None, "{words:?}");
    }
}

#[test]
fn answers_to_the_word_rex() {
    assert_eq!(rex(installed()).noun(), "rex");
}

#[test]
fn session_start_prints_the_text_for_the_agent_it_names() {
    let session_start = |agent: &str| Ok(format!("text for {agent}"));
    let rex = RexCommand {
        config: &FakeConfig,
        pwe: installed(),
        session_start: &session_start,
    };

    assert_eq!(
        rex.run(&["session-start", "--agent", "omp"]),
        Some(Answer::success("text for omp".to_string()))
    );
}

#[test]
fn session_start_that_fails_prints_one_error_line_and_exits_1() {
    let session_start = |_agent: &str| {
        Err(SourceFailure {
            kind: FailureKind::Refused,
            message: "rex: no\u{1b}[31m server".to_string(),
        })
    };
    let rex = RexCommand {
        config: &FakeConfig,
        pwe: installed(),
        session_start: &session_start,
    };

    assert_eq!(
        rex.run(&["session-start", "--agent", "omp"]),
        Some(Answer::runtime_failure(
            "pwe: rex: no[31m server\n".to_string()
        ))
    );
}
