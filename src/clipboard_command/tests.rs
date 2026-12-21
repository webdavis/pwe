use super::ClipboardCommand;
use crate::command::{Answer, Command};
use clipboard::{ClipboardReader, Held};

struct ReaderStub {
    held: Held,
}

impl ClipboardReader for ReaderStub {
    fn held(&self) -> Held {
        self.held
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
    let reader = ReaderStub { held: an_image() };
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(answer, Some(Answer::success("image\n".to_string())));
}
