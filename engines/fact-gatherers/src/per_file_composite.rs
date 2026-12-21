#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FileReader};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};

pub type StartFactGatherer<'a> = dyn Fn(&Path) -> Box<dyn FactGatherer + 'a> + 'a;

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
            return (all_facts, all_failures);
        };
        let mut started = self.started.borrow_mut();
        for name in self.reader.entries(folder).unwrap_or_default() {
            let gatherer = started
                .entry(name)
                .or_insert_with_key(|name| (self.start)(&folder.join(name)));
            let (facts, failures) = gatherer.gather();
            all_facts.extend(facts);
            all_failures.extend(failures);
        }
        (all_facts, all_failures)
    }
}
