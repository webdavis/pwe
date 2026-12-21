mod support;

use support::Scratch;

#[test]
fn an_unknown_command_is_refused_on_standard_error_with_exit_code_2() {
    let scratch = Scratch::new("unknown-command");

    let ran = scratch.pwe(&["fly", "away"]).output().unwrap();

    assert_eq!(String::from_utf8_lossy(&ran.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        "pwe: unknown command \"fly away\"\nRun: pwe help\n"
    );
    assert_eq!(ran.status.code(), Some(2));
}
