#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FileReader, InspectionFailure};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::error::Error;
use std::path::{Path, PathBuf};

pub type StartFactGatherer<'a> =
    dyn Fn(&Path) -> Result<Box<dyn FactGatherer + 'a>, Box<dyn Error>> + 'a;

pub struct FactGathererPerFileComposite<'a> {
    reader: &'a dyn FileReader,
    folder: Option<PathBuf>,
    start: &'a StartFactGatherer<'a>,
    started: RefCell<BTreeMap<String, Box<dyn FactGatherer + 'a>>>,
}

impl<'a> FactGathererPerFileComposite<'a> {
    pub fn new(
        reader: &'a dyn FileReader,
        folder: Option<PathBuf>,
        start: &'a StartFactGatherer<'a>,
    ) -> Self {
        Self {
            reader,
            folder,
            start,
            started: RefCell::new(BTreeMap::new()),
        }
    }
}

impl FactGatherer for FactGathererPerFileComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut all_facts, mut all_failures) = (vec![], vec![]);
        let Some(folder) = &self.folder else {
            return (all_facts, vec!["no folder to read files from".into()]);
        };
        let names = match self.reader.entries(folder) {
            Ok(names) => names,
            Err(failure) => {
                let failure = InspectionFailure {
                    identity: None,
                    kind: failure.kind,
                    message: failure.message,
                };
                return (all_facts, vec![Box::new(failure)]);
            }
        };
        let mut started = self.started.borrow_mut();
        started.retain(|name, _| names.contains(name));
        for name in names {
            let gatherer = match started.entry(name) {
                Entry::Occupied(gatherer) => gatherer.into_mut(),
                Entry::Vacant(file) => match (self.start)(&folder.join(file.key())) {
                    Ok(gatherer) => file.insert(gatherer),
                    Err(failure) => {
                        all_failures.push(failure);
                        continue;
                    }
                },
            };
            let (facts, failures) = gatherer.gather();
            all_facts.extend(facts);
            all_failures.extend(failures);
        }
        (all_facts, all_failures)
    }
}
