#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record {
    Missing,
    Unreadable,
    Kept { running: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    NeverRan,
    Running,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnreadableRecord;

pub fn service(record: Record) -> Result<Service, UnreadableRecord> {
    match record {
        Record::Missing => Ok(Service::NeverRan),
        Record::Unreadable => Err(UnreadableRecord),
        Record::Kept { running: true } => Ok(Service::Running),
        Record::Kept { running: false } => Ok(Service::Stopped),
    }
}
