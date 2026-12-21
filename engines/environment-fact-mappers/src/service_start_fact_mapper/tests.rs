use super::ServiceStartEnvironmentFactMapper;
use environment::{
    EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, FailureKind,
    InspectionFailure, Subject,
};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

#[test]
fn the_start_ps_gives_is_the_service_process_with_its_id() {
    let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    let mapper = ServiceStartEnvironmentFactMapper { pid: 777 };

    assert_eq!(
        mapper.map("Fri Dec 18 07:30:51 2026    \n", observed),
        Ok(vec![EnvironmentFact {
            identity: FactIdentity {
                subject: Subject::Machine,
                key: "service.process".to_string(),
            },
            value: FactValue::Pieces(BTreeMap::from([
                ("pid".to_string(), FactValue::Number(777.0)),
                (
                    "started".to_string(),
                    FactValue::Text("Fri Dec 18 07:30:51 2026".to_string()),
                ),
            ])),
            observed,
            since: None,
        }])
    );
}

#[test]
fn an_empty_answer_is_a_failure_to_read_the_service_process() {
    let mapper = ServiceStartEnvironmentFactMapper { pid: 777 };

    for answer in ["", "  \n"] {
        assert_eq!(
            mapper.map(answer, SystemTime::UNIX_EPOCH),
            Err(InspectionFailure {
                identity: Some(FactIdentity {
                    subject: Subject::Machine,
                    key: "service.process".to_string(),
                }),
                kind: FailureKind::Unreadable,
                message: "ps: no start time for process 777".to_string(),
            })
        );
    }
}
