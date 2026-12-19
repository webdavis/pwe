use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use service::InspectionTrigger;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

pub struct FileChangeInspectionTrigger {
    watcher: Option<RecommendedWatcher>,
    changes: Receiver<()>,
    at_most: Duration,
}

impl FileChangeInspectionTrigger {
    pub const AT_MOST_A_SECOND: Duration = Duration::from_secs(1);

    pub fn watching(folder: Option<&Path>, at_most: Duration) -> Self {
        let (changed, changes) = channel();
        let watcher = folder.and_then(|folder| {
            std::fs::create_dir_all(folder).ok()?;
            let mut watcher = notify::recommended_watcher(move |_| {
                let _ = changed.send(());
            })
            .ok()?;
            watcher.watch(folder, RecursiveMode::Recursive).ok()?;
            Some(watcher)
        });
        Self {
            watcher,
            changes,
            at_most,
        }
    }
}

impl InspectionTrigger for FileChangeInspectionTrigger {
    fn wait(&self) -> bool {
        if self.watcher.is_none() {
            std::thread::sleep(self.at_most);
            return true;
        }
        let _ = self.changes.recv_timeout(self.at_most);
        while self.changes.try_recv().is_ok() {}
        true
    }
}
