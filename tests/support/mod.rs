use std::path::PathBuf;
use std::process::Command;

pub struct Scratch {
    pub folder: PathBuf,
}

impl Scratch {
    pub fn new(test: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("pwe-program-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("home")).unwrap();
        std::fs::create_dir_all(folder.join("state")).unwrap();
        std::fs::create_dir_all(folder.join("bin")).unwrap();
        Self { folder }
    }

    pub fn pwe(&self, words: &[&str]) -> Command {
        let mut pwe = Command::new(env!("CARGO_BIN_EXE_pwe"));
        pwe.args(words)
            .current_dir(&self.folder)
            .env("HOME", self.folder.join("home"))
            .env("XDG_STATE_HOME", self.folder.join("state"))
            .env("PATH", self.folder.join("bin"));
        pwe
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}
