use super::ClipboardCommand;
use crate::command::{Answer, Command};
use clipboard::{ClipboardFailure, ClipboardReader, Held};

struct ReaderStub {
    held: Result<Held, ClipboardFailure>,
}

impl ClipboardReader for ReaderStub {
    fn held(&self) -> Result<Held, ClipboardFailure> {
        self.held.clone()
    }
}

fn an_image() -> Held {
    Held {
        image: true,
        plain_text: false,
        rich_text: false,
        file: false,
    }
}

#[test]
fn get_kind_prints_the_kind_of_what_the_clipboard_holds() {
    let reader = ReaderStub {
        held: Ok(an_image()),
    };
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(answer, Some(Answer::success("image\n".to_string())));
}

#[test]
fn get_kind_prints_the_failure_and_exits_1_when_the_clipboard_cannot_be_read() {
    let reader = ReaderStub {
        held: Err(ClipboardFailure {
            message: "clipboard: no pasteboard named \"gone\"".to_string(),
        }),
    };
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(
        answer,
        Some(Answer::runtime_failure(
            "pwe: clipboard: no pasteboard named \"gone\"\n".to_string()
        ))
    );
}
