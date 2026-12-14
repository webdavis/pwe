#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    Account { provider: String, account: String },
    Folder { path: String },
    Machine,
    Session { harness: String, session: String },
}
