#[cfg(test)]
mod tests;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSData, NSString};
use std::sync::atomic::{AtomicUsize, Ordering};

static MADE: AtomicUsize = AtomicUsize::new(0);

pub struct PrivatePasteboard {
    pasteboard: Retained<NSPasteboard>,
}

impl PrivatePasteboard {
    pub fn holding(types: &[&str]) -> Self {
        let name = format!(
            "pwe-test-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let pasteboard = NSPasteboard::pasteboardWithName(&NSString::from_str(&name));
        pasteboard.clearContents();
        for kind in types {
            pasteboard
                .setData_forType(Some(&NSData::with_bytes(b"pwe")), &NSString::from_str(kind));
        }
        Self { pasteboard }
    }

    pub fn name(&self) -> String {
        self.pasteboard.name().to_string()
    }
}

impl Drop for PrivatePasteboard {
    fn drop(&mut self) {
        let _: () = unsafe { msg_send![&*self.pasteboard, releaseGlobally] };
    }
}
