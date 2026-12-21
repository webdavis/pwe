use crate::Held;

pub trait ClipboardReader {
    fn held(&self) -> Held;
}
