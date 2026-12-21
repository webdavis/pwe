use agent::UnknownReason;

pub fn unknown_reason(reason: &UnknownReason) -> String {
    match reason {
        UnknownReason::NothingSaid => "no report has said its state".to_string(),
        UnknownReason::ProcessUnreported => {
            "its harness did not say which process runs it".to_string()
        }
        UnknownReason::ProcessUnreadable => {
            "pwe cannot understand which process its harness said runs it".to_string()
        }
        UnknownReason::StateNotKnown { word } => {
            format!("reported a state pwe does not know: {word}")
        }
        UnknownReason::ReportsMissing { first, last } if first == last => {
            format!("report {first} was not received")
        }
        UnknownReason::ReportsMissing { first, last } => {
            format!("reports {first} to {last} were not received")
        }
        UnknownReason::ReportUnusable { detail } => {
            format!("a report could not be used: {detail}")
        }
        UnknownReason::JournalUnreadable { detail } => {
            format!("its journal cannot be read: {detail}")
        }
    }
}
