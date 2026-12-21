#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record {
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    NeverRan,
}

pub fn service(record: Record) -> Service {
    match record {
        Record::Missing => Service::NeverRan,
    }
}
