#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    Account { provider: String, account: String },
    Folder { path: String },
    Machine,
    Session { harness: String, session: String },
}

impl Subject {
    pub fn is_session(&self) -> bool {
        matches!(self, Subject::Session { .. })
    }
}
