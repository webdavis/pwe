use super::answer;

#[test]
fn a_command_that_succeeded_answers_with_what_it_printed() {
    assert_eq!(
        answer("git", true, b"main\n", b""),
        Ok("main\n".to_string())
    );
}
