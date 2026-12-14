#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Unavailable,
    Refused,
    Unreadable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SourceFailure {
    pub kind: FailureKind,
    pub message: String,
}
