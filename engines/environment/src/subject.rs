#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    Folder { path: String },
}
