#[cfg(test)]
mod tests;

use crate::Window;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub name: String,
    pub reported: SystemTime,
    pub windows: Vec<Window>,
}

pub fn current(accounts: Vec<Account>) -> Option<Account> {
    accounts.into_iter().max_by_key(|account| account.reported)
}
