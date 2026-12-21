use objc2::msg_send;
use objc2::rc::Retained;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSData, NSString};

pub struct PrivatePasteboard {
    pasteboard: Retained<NSPasteboard>,
}

impl PrivatePasteboard {
    pub fn holding(types: &[&str]) -> Self {
        let pasteboard = NSPasteboard::pasteboardWithUniqueName();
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
