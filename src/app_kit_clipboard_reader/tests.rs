use super::AppKitClipboardReader;
use crate::private_pasteboard::PrivatePasteboard;
use clipboard::{ClipboardReader, Held};

fn nothing() -> Held {
    Held {
        image: false,
        plain_text: false,
        rich_text: false,
        file: false,
    }
}

#[test]
fn a_pasteboard_holding_a_png_holds_an_image() {
    let pasteboard = PrivatePasteboard::holding(&["public.png"]);

    let held = AppKitClipboardReader
        .held(Some(&pasteboard.name()))
        .unwrap();

    assert_eq!(
        held,
        Held {
            image: true,
            ..nothing()
        }
    );
}

#[test]
fn a_pasteboard_holding_utf8_text_holds_plain_text() {
    let pasteboard = PrivatePasteboard::holding(&["public.utf8-plain-text"]);

    let held = AppKitClipboardReader
        .held(Some(&pasteboard.name()))
        .unwrap();

    assert_eq!(
        held,
        Held {
            plain_text: true,
            ..nothing()
        }
    );
}

#[test]
fn a_pasteboard_holding_rtf_holds_rich_text() {
    let pasteboard = PrivatePasteboard::holding(&["public.rtf"]);

    let held = AppKitClipboardReader
        .held(Some(&pasteboard.name()))
        .unwrap();

    assert!(held.rich_text);
}

#[test]
fn a_pasteboard_holding_a_file_url_holds_a_file() {
    let pasteboard = PrivatePasteboard::holding(&["public.file-url"]);

    let held = AppKitClipboardReader
        .held(Some(&pasteboard.name()))
        .unwrap();

    assert!(held.file);
}

#[test]
fn an_empty_pasteboard_holds_nothing() {
    let pasteboard = PrivatePasteboard::holding(&[]);

    let held = AppKitClipboardReader
        .held(Some(&pasteboard.name()))
        .unwrap();

    assert_eq!(held, nothing());
}
