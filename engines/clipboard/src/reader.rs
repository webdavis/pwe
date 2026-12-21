use crate::Held;

pub trait ClipboardReader {
    fn held(&self) -> Result<Held, ClipboardFailure>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClipboardFailure {
    pub message: String,
}
