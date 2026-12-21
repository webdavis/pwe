#[cfg(test)]
mod tests;

use crate::FactGatherer;
use environment::{EnvironmentFact, FileReader};
use std::error::Error;
use std::path::{Path, PathBuf};

pub type StartFactGatherer<'a> = dyn Fn(&Path) -> Box<dyn FactGatherer + 'a> + 'a;

pub struct FactGathererPerFileComposite<'a> {
    reader: &'a dyn FileReader,
    folder: Option<PathBuf>,
    start: &'a StartFactGatherer<'a>,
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
        }
    }
}

impl FactGatherer for FactGathererPerFileComposite<'_> {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        let (mut all_facts, mut all_failures) = (vec![], vec![]);
        let Some(folder) = &self.folder else {
            return (all_facts, all_failures);
        };
        for name in self.reader.entries(folder).unwrap_or_default() {
            let (facts, failures) = (self.start)(&folder.join(name)).gather();
            all_facts.extend(facts);
            all_failures.extend(failures);
        }
        (all_facts, all_failures)
    }
}
