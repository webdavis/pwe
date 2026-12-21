use super::state_folder;
use serde_json::Value;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[test]
fn state_folder_follows_every_case_of_the_shared_contract() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../contract/state-folder.json")).unwrap();

    for case in cases {
        let found = state_folder(
            case["xdg_state_home"].as_str().map(OsStr::new),
            case["home"].as_str().map(Path::new),
        );

        assert_eq!(
            found,
            case["state_folder"].as_str().map(PathBuf::from),
            "{case}"
        );
    }
}
