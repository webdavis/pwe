use super::{Held, Kind, kind};

fn nothing() -> Held {
    Held {
        image: false,
        plain_text: false,
        rich_text: false,
        file: false,
    }
}

#[test]
fn a_clipboard_that_holds_only_an_image_is_an_image() {
    let held = Held {
        image: true,
        ..nothing()
    };

    let found = kind(held);

    assert_eq!(found, Kind::Image);
}

#[test]
fn a_clipboard_that_holds_text_is_text() {
    let held = Held {
        plain_text: true,
        ..nothing()
    };

    let found = kind(held);

    assert_eq!(found, Kind::Text);
}

#[test]
fn a_clipboard_that_holds_neither_is_other() {
    let held = nothing();

    let found = kind(held);

    assert_eq!(found, Kind::Other);
}

#[test]
fn an_image_with_plain_text_beside_it_is_an_image() {
    let held = Held {
        image: true,
        plain_text: true,
        ..nothing()
    };

    let found = kind(held);

    assert_eq!(found, Kind::Image);
}

#[test]
fn an_image_beside_rich_text_is_text() {
    let held = Held {
        image: true,
        rich_text: true,
        ..nothing()
    };

    let found = kind(held);

    assert_eq!(found, Kind::Text);
}

#[test]
fn a_copied_file_is_never_an_image() {
    let held = Held {
        image: true,
        file: true,
        ..nothing()
    };

    let found = kind(held);

    assert_eq!(found, Kind::Other);
}
