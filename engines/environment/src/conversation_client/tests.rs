use super::ConversationEnvironmentClient;
use crate::{CommandConversation, EnvironmentClient, FailureKind, SourceFailure};
use std::cell::RefCell;
use std::time::Duration;

struct ConversationSpy {
    conversations: RefCell<Vec<(Vec<String>, Vec<String>, bool, Duration)>>,
    answer: Result<Vec<String>, SourceFailure>,
}

impl CommandConversation for ConversationSpy {
    fn converse(
        &self,
        words: &[&str],
        said: &[&str],
        heard_enough: &dyn Fn(&[String]) -> bool,
        within: Duration,
    ) -> Result<Vec<String>, SourceFailure> {
        let lines = |words: &[&str]| words.iter().map(|word| word.to_string()).collect();
        let enough = heard_enough(self.answer.as_deref().unwrap_or_default());
        self.conversations
            .borrow_mut()
            .push((lines(words), lines(said), enough, within));
        self.answer.clone()
    }
}

fn conversation_answering(answer: Result<&[&str], &str>) -> ConversationSpy {
    ConversationSpy {
        conversations: RefCell::new(vec![]),
        answer: answer
            .map(|lines| lines.iter().map(|line| line.to_string()).collect())
            .map_err(|message| SourceFailure {
                kind: FailureKind::Unavailable,
                message: message.to_string(),
            }),
    }
}

fn make_sut(conversation: &ConversationSpy) -> ConversationEnvironmentClient<'_> {
    ConversationEnvironmentClient {
        conversation,
        command: &["talk"],
        said: &["hello", "who are you"],
        heard_enough: &|heard| heard.len() == 2,
        within: Duration::from_secs(3),
    }
}

#[test]
fn fetch_has_its_conversation_with_its_command_and_returns_the_lines_it_heard() {
    let conversation = conversation_answering(Ok(&["hi", "a program"]));
    let sut = make_sut(&conversation);

    let answer = sut.fetch();

    assert_eq!(answer, Ok("hi\na program".to_string()));
    assert_eq!(
        *conversation.conversations.borrow(),
        vec![(
            vec!["talk".to_string()],
            vec!["hello".to_string(), "who are you".to_string()],
            true,
            Duration::from_secs(3)
        )]
    );
}

#[test]
fn fetch_returns_the_failure_of_its_conversation() {
    let conversation = conversation_answering(Err("talk: no answer within 3s"));
    let sut = make_sut(&conversation);

    assert_eq!(
        sut.fetch(),
        Err(SourceFailure {
            kind: FailureKind::Unavailable,
            message: "talk: no answer within 3s".to_string()
        })
    );
}
