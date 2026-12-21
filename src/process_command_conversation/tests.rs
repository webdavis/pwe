use super::ProcessCommandConversation;
use environment::CommandConversation;
use std::time::Duration;

#[test]
fn a_conversation_returns_the_lines_the_program_printed_once_the_caller_heard_enough() {
    let heard = ProcessCommandConversation.converse(
        &["/bin/cat"],
        &["one", "two", "three"],
        &|heard| heard.last().map(String::as_str) == Some("two"),
        Duration::from_secs(5),
    );

    assert_eq!(heard, Ok(vec!["one".to_string(), "two".to_string()]));
}
