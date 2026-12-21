#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    Folder { path: String },
    Session { harness: String, session: String },
}
