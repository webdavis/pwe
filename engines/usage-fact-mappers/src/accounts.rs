#[cfg(test)]
mod tests;

use crate::pieces::number;
use environment::{EnvironmentFact, Subject, from_milliseconds};
use usage::{Account, Window};

pub fn accounts(facts: &[EnvironmentFact], provider: &str) -> Vec<Account> {
    let mut accounts: Vec<Account> = Vec::new();
    for fact in facts {
        let Subject::Account {
            provider: id,
            account: name,
        } = &fact.identity.subject
        else {
            continue;
        };
        let Some(window) = fact.identity.key.strip_prefix("quota.") else {
            continue;
        };
        if id != provider {
            continue;
        }
        let at = match accounts.iter().position(|account| &account.name == name) {
            Some(at) => at,
            None => {
                accounts.push(Account {
                    name: name.clone(),
                    reported: fact.observed,
                    windows: vec![],
                });
                accounts.len() - 1
            }
        };
        let account = &mut accounts[at];
        account.reported = account.reported.max(fact.observed);
        if let Some(used_percent) = number(fact, "used_percent") {
            account.windows.push(Window {
                name: window.to_string(),
                used_percent,
                read: fact.observed,
                resets_at: number(fact, "resets_at_ms")
                    .map(|resets_at| from_milliseconds(resets_at as u64)),
            });
        }
    }
    accounts
}
