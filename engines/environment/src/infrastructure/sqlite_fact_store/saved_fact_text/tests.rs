use super::{decode_subject, decode_value, encode_subject, encode_value};
use crate::{FactValue, Subject};
use std::collections::BTreeMap;

#[test]
fn a_text_value_is_read_back_from_what_encode_value_wrote() {
    let value = FactValue::Text("feat/\"quoted\"\n".to_string());

    assert_eq!(decode_value(&encode_value(&value)), Ok(value));
}

#[test]
fn a_value_that_is_not_json_is_refused_with_what_was_read() {
    assert_eq!(
        decode_value("main"),
        Err("unreadable value: main".to_string())
    );
}

#[test]
fn a_value_of_a_shape_pwe_does_not_have_is_refused() {
    for raw in ["true", "null", "[1]"] {
        assert_eq!(decode_value(raw), Err(format!("unknown value: {raw}")));
    }
}

#[test]
fn a_number_value_is_written_as_a_json_number_and_read_back() {
    for (value, json) in [
        (FactValue::Number(17_179_869_184.0), "17179869184"),
        (FactValue::Number(1.52), "1.52"),
    ] {
        assert_eq!(encode_value(&value), json);
        assert_eq!(decode_value(json), Ok(value));
    }
}

#[test]
fn named_pieces_are_written_as_a_json_object_in_name_order_and_read_back() {
    let value = FactValue::Pieces(BTreeMap::from([
        ("used_bytes".to_string(), FactValue::Number(8.0)),
        ("total_bytes".to_string(), FactValue::Number(16.0)),
        ("unit".to_string(), FactValue::Text("bytes".to_string())),
    ]));
    let json = r#"{"total_bytes":16,"unit":"bytes","used_bytes":8}"#;

    assert_eq!(encode_value(&value), json);
    assert_eq!(decode_value(json), Ok(value));
}

#[test]
fn pieces_holding_a_shape_pwe_does_not_have_are_refused() {
    let raw = r#"{"used":true}"#;

    assert_eq!(decode_value(raw), Err(format!("unknown value: {raw}")));
}

#[test]
fn a_folder_subject_is_read_back_from_what_encode_subject_wrote() {
    let subject = Subject::Folder {
        path: "/work/\"pwe\"".to_string(),
    };

    assert_eq!(decode_subject(&encode_subject(&subject)), Ok(subject));
}

#[test]
fn a_subject_of_a_type_pwe_does_not_have_is_refused() {
    for raw in [
        r#"{"type":"planet","name":"mars"}"#,
        r#"{"path":"/work"}"#,
        "7",
        "{",
    ] {
        assert_eq!(decode_subject(raw), Err(format!("unknown subject: {raw}")));
    }
}

#[test]
fn a_session_subject_names_its_harness_and_its_session_and_is_read_back() {
    let subject = Subject::Session {
        harness: "omp".to_string(),
        session: "01a2".to_string(),
    };
    let json = r#"{"type":"session","harness":"omp","session":"01a2"}"#;

    assert_eq!(encode_subject(&subject), json);
    assert_eq!(decode_subject(json), Ok(subject));
}

#[test]
fn the_machine_subject_has_no_parts_and_is_read_back() {
    let json = r#"{"type":"machine"}"#;

    assert_eq!(encode_subject(&Subject::Machine), json);
    assert_eq!(decode_subject(json), Ok(Subject::Machine));
}

#[test]
fn an_account_subject_names_its_provider_and_its_account_and_is_read_back() {
    let subject = Subject::Account {
        provider: "anthropic".to_string(),
        account: "me@example.com".to_string(),
    };
    let json = r#"{"type":"account","provider":"anthropic","account":"me@example.com"}"#;

    assert_eq!(encode_subject(&subject), json);
    assert_eq!(decode_subject(json), Ok(subject));
}

#[test]
fn a_pull_request_subject_names_its_repository_and_its_number_and_is_read_back() {
    let subject = Subject::PullRequest {
        repository: "example-owner/lantern".to_string(),
        number: 25,
    };
    let json = r#"{"type":"pull_request","repository":"example-owner/lantern","number":25}"#;

    assert_eq!(encode_subject(&subject), json);
    assert_eq!(decode_subject(json), Ok(subject));
}

#[test]
fn a_number_that_is_not_finite_is_written_as_json_null() {
    assert_eq!(encode_value(&FactValue::Number(f64::INFINITY)), "null");
}

#[test]
fn a_text_value_holding_a_backslash_is_read_back_from_what_encode_value_wrote() {
    let value = FactValue::Text("C:\\work\\pwe".to_string());

    assert_eq!(decode_value(&encode_value(&value)), Ok(value));
}
