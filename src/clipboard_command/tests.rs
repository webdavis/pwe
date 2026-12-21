use super::ClipboardCommand;
use crate::command::{Answer, Command};
use clipboard::{ClipboardFailure, ClipboardReader, Held};

struct ReaderStub {
    general: Result<Held, ClipboardFailure>,
    named: Vec<(&'static str, Held)>,
}

impl ClipboardReader for ReaderStub {
    fn held(&self, pasteboard: Option<&str>) -> Result<Held, ClipboardFailure> {
        match pasteboard {
            None => self.general.clone(),
            Some(name) => self
                .named
                .iter()
                .find(|(named, _)| *named == name)
                .map(|(_, held)| *held)
                .ok_or(ClipboardFailure {
                    message: format!("no pasteboard named {name}"),
                }),
        }
    }
}

fn reader(general: Result<Held, ClipboardFailure>) -> ReaderStub {
    ReaderStub {
        general,
        named: vec![],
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

fn some_text() -> Held {
    Held {
        image: false,
        plain_text: true,
        rich_text: false,
        file: false,
    }
}

#[test]
fn get_kind_prints_the_kind_of_what_the_clipboard_holds() {
    let reader = reader(Ok(an_image()));
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(answer, Some(Answer::success("image\n".to_string())));
}

#[test]
fn get_kind_prints_the_failure_and_exits_1_when_the_clipboard_cannot_be_read() {
    let reader = reader(Err(ClipboardFailure {
        message: "clipboard: no pasteboard named \"gone\"".to_string(),
    }));
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(
        answer,
        Some(Answer::runtime_failure(
            "pwe: clipboard: no pasteboard named \"gone\"\n".to_string()
        ))
    );
}

#[test]
fn get_kind_with_a_pasteboard_reads_the_pasteboard_it_names() {
    let reader = ReaderStub {
        general: Ok(some_text()),
        named: vec![("pwe-test", an_image())],
    };
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind", "--pasteboard", "pwe-test"]);

    assert_eq!(answer, Some(Answer::success("image\n".to_string())));
}

#[test]
fn get_kind_prints_text_when_the_clipboard_holds_text() {
    let reader = reader(Ok(some_text()));
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(answer, Some(Answer::success("text\n".to_string())));
}

#[test]
fn get_kind_prints_other_when_the_clipboard_holds_neither_an_image_nor_text() {
    let reader = reader(Ok(Held {
        image: false,
        plain_text: false,
        rich_text: false,
        file: false,
    }));
    let command = ClipboardCommand { reader: &reader };

    let answer = command.run(&["get", "kind"]);

    assert_eq!(answer, Some(Answer::success("other\n".to_string())));
}

#[test]
fn words_clipboard_does_not_have_are_left_to_the_caller() {
    let reader = reader(Ok(an_image()));
    let command = ClipboardCommand { reader: &reader };

    for words in [
        &["get"][..],
        &["get", "kind", "--pasteboard"],
        &["set", "kind"],
    ] {
        assert_eq!(command.run(words), None, "{words:?}");
    }
}
