#[cfg(test)]
mod tests;

use clipboard::{ClipboardFailure, ClipboardReader, Held};
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSArray, NSString, ns_string};

pub struct AppKitClipboardReader;

impl ClipboardReader for AppKitClipboardReader {
    fn held(&self, pasteboard: Option<&str>) -> Result<Held, ClipboardFailure> {
        let pasteboard = match pasteboard {
            Some(name) => NSPasteboard::pasteboardWithName(&NSString::from_str(name)),
            None => NSPasteboard::generalPasteboard(),
        };
        let holds = |kind: &NSString| {
            pasteboard.canReadItemWithDataConformingToTypes(&NSArray::from_slice(&[kind]))
        };
        Ok(Held {
            image: holds(ns_string!("public.image")),
            plain_text: holds(ns_string!("public.plain-text")),
            rich_text: holds(ns_string!("public.rtf")),
            file: holds(ns_string!("public.file-url")),
        })
    }
}
