#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    Account { provider: String, account: String },
    Folder { path: String },
    Machine,
    PullRequest { repository: String, number: u64 },
    Session { harness: String, session: String },
}
