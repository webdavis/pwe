#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn state_folder(xdg_state_home: Option<&OsStr>, home: Option<&Path>) -> Option<PathBuf> {
    xdg_state_home
        .map(Path::new)
        .filter(|state| state.is_absolute())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".local/state")))
        .map(|state| state.join("pwe"))
}

pub fn saved_facts(state: &Path) -> PathBuf {
    state.join("environment.sqlite")
}

pub fn journal_folder(state: &Path) -> PathBuf {
    state.join("journal")
}

pub fn service_log(home: &Path) -> PathBuf {
    home.join("Library/Logs/pwe-service.log")
}
