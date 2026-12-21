use super::StderrFailureLog;
use fact_gatherers::FailureLog;
use std::error::Error;
use std::process::Command;

const WRITING: &str = "PWE_TEST_WRITES_FAILURES";

fn written_to_standard_error(test: &str, failures: impl Fn() -> Vec<Box<dyn Error>>) -> String {
    if std::env::var_os(WRITING).is_some() {
        StderrFailureLog.write(&failures());
        std::process::exit(0);
    }
    let ran = Command::new(std::env::current_exe().unwrap())
        .args([
            &format!("stderr_failure_log::tests::{test}"),
            "--exact",
            "--nocapture",
        ])
        .env(WRITING, "1")
        .output()
        .unwrap();
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

#[test]
fn each_failure_is_written_to_standard_error_on_a_line_of_its_own() {
    let written = written_to_standard_error(
        "each_failure_is_written_to_standard_error_on_a_line_of_its_own",
        || vec!["saved facts: disk full".into(), "gh: not installed".into()],
    );

    assert_eq!(
        written,
        "pwe: saved facts: disk full\npwe: gh: not installed\n"
    );
}

#[test]
fn writing_no_failures_says_recording_works_again() {
    let written =
        written_to_standard_error("writing_no_failures_says_recording_works_again", Vec::new);

    assert_eq!(written, "pwe: recording again without failures\n");
}
