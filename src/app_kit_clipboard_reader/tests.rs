use super::AppKitClipboardReader;
use clipboard::{ClipboardReader, Held};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSData, NSString};

struct PrivatePasteboard {
    pasteboard: Retained<NSPasteboard>,
}

impl PrivatePasteboard {
    fn holding(types: &[&str]) -> Self {
        let pasteboard = NSPasteboard::pasteboardWithUniqueName();
        pasteboard.clearContents();
        for kind in types {
            pasteboard
                .setData_forType(Some(&NSData::with_bytes(b"pwe")), &NSString::from_str(kind));
        }
        Self { pasteboard }
    }

    fn name(&self) -> String {
        self.pasteboard.name().to_string()
    }
}

impl Drop for PrivatePasteboard {
    fn drop(&mut self) {
        let _: () = unsafe { msg_send![&*self.pasteboard, releaseGlobally] };
    }
}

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
