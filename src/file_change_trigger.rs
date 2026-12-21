#[cfg(test)]
mod tests;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use service::Trigger;
use std::error::Error;
use std::fmt::Display;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};

pub struct FileChangeTrigger {
    _watcher: RecommendedWatcher,
    changes: Receiver<()>,
}

impl FileChangeTrigger {
    pub fn watching(folder: Option<&Path>) -> Result<Self, Box<dyn Error>> {
        let folder = folder.ok_or("no folder to watch")?;
        let cannot = |error: &dyn Display| format!("cannot watch {}: {error}", folder.display());
        std::fs::create_dir_all(folder).map_err(|error| cannot(&error))?;
        let (changed, changes) = channel();
        let mut watcher = notify::recommended_watcher(move |_| {
            let _ = changed.send(());
        })
        .map_err(|error| cannot(&error))?;
        watcher
            .watch(folder, RecursiveMode::Recursive)
            .map_err(|error| cannot(&error))?;
        Ok(Self {
            _watcher: watcher,
            changes,
        })
    }
}

impl Trigger for FileChangeTrigger {
    fn fired(&self) -> bool {
        if self.changes.recv().is_err() {
            return false;
        }
        while self.changes.try_recv().is_ok() {}
        true
    }
}
