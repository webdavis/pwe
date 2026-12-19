use std::time::SystemTime;

pub trait Clock {
    fn now(&self) -> SystemTime;
}
