use super::session_naming;
use environment::{FailureKind, SourceFailure};

fn settings(held: &str) -> String {
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<plist version=\"1.0\">\n",
            "{}\n",
            "</plist>\n"
        ),
        held
    )
}

fn naming(value: &str) -> String {
    settings(&format!(
        "<dict>\n\t<key>rex.agents.names-sessions</key>\n\t{value}\n</dict>"
    ))
}

#[test]
fn an_answer_that_is_not_the_settings_plist_is_a_failure_saying_so() {
    assert_eq!(
        session_naming("Rex is not installed\n"),
        Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "defaults did not answer with the Rex app's settings".to_string(),
        })
    );
}

#[test]
fn a_setting_held_as_true_or_1_says_yes() {
    for value in ["<true/>", "<integer>1</integer>", "<string>1</string>"] {
        assert_eq!(session_naming(&naming(value)), Ok(Some(true)), "{value}");
    }
}

#[test]
fn a_setting_held_as_false_or_0_says_no() {
    for value in ["<false/>", "<integer>0</integer>", "<string>0</string>"] {
        assert_eq!(session_naming(&naming(value)), Ok(Some(false)), "{value}");
    }
}

#[test]
fn settings_without_the_session_naming_setting_say_it_is_not_set() {
    let without =
        settings("<dict>\n\t<key>rex.window.width</key>\n\t<integer>800</integer>\n</dict>");

    assert_eq!(session_naming(&without), Ok(None));
}

#[test]
fn a_rex_app_that_never_saved_its_settings_has_no_session_naming_setting() {
    assert_eq!(session_naming(&settings("<dict/>")), Ok(None));
}

#[test]
fn a_setting_held_as_anything_but_yes_or_no_is_a_failure_naming_what_it_held() {
    assert_eq!(
        session_naming(&naming("<string>maybe</string>")),
        Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: concat!(
                "the Rex app's session naming setting is neither yes nor no: ",
                "<string>maybe</string>"
            )
            .to_string(),
        })
    );
}
