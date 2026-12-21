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
