#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record {
    Missing,
    Kept { running: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    NeverRan,
    Running,
    Stopped,
}

pub fn service(record: Record) -> Service {
    match record {
        Record::Missing => Service::NeverRan,
        Record::Kept { running: true } => Service::Running,
        Record::Kept { running: false } => Service::Stopped,
    }
}
