use super::ServiceProcessEnvironmentFactMapper;
use environment::{EnvironmentFact, EnvironmentFactMapper, FactIdentity, FactValue, Subject};
use std::time::{Duration, SystemTime};

const LISTING: &str = "  361 Thu Apr  1 07:48:40 1976    \n  777 Fri Dec 18 07:30:51 2026    \n";

fn service_state(state: &str, observed: SystemTime) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Machine,
            key: "service.state".to_string(),
        },
        value: FactValue::Text(state.to_string()),
        observed,
        since: None,
    }
}

#[test]
fn a_process_with_the_same_id_and_start_is_the_service_running() {
    let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    let mapper = ServiceProcessEnvironmentFactMapper {
        pid: 777,
        started: "Fri Dec 18 07:30:51 2026".to_string(),
    };

    assert_eq!(
        mapper.map(LISTING, observed),
        Ok(vec![service_state("running", observed)])
    );
}
