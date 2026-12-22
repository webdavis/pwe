use super::FactGathererWithSessionReportsDecorator;
use environment::{
    EnvironmentFact, EnvironmentHistory, FactIdentity, FactValue, FailureKind, InspectionFailure,
    Subject,
};
use fact_gatherers::FactGatherer;
use std::cell::RefCell;
use std::error::Error;
use std::time::{Duration, SystemTime};

struct GathererStub {
    facts: Vec<EnvironmentFact>,
}

impl FactGatherer for GathererStub {
    fn gather(&self) -> (Vec<EnvironmentFact>, Vec<Box<dyn Error>>) {
        (
            self.facts.clone(),
            vec!["git.branch: not a repository".into()],
        )
    }
}

struct HistorySpy {
    history: Result<Vec<EnvironmentFact>, InspectionFailure>,
    asked: RefCell<Vec<FactIdentity>>,
}

impl EnvironmentHistory for HistorySpy {
    fn inspect_between(
        &self,
        _since: SystemTime,
        _until: SystemTime,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        Ok(vec![])
    }

    fn inspect_history(
        &self,
        identity: &FactIdentity,
    ) -> Result<Vec<EnvironmentFact>, InspectionFailure> {
        self.asked.borrow_mut().push(identity.clone());
        self.history.clone()
    }
}

fn about_session(key: &str, value: &str, second: u64) -> EnvironmentFact {
    EnvironmentFact {
        identity: FactIdentity {
            subject: Subject::Session {
                harness: "omp".to_string(),
                session: "01a2".to_string(),
            },
            key: key.to_string(),
        },
        value: FactValue::Text(value.to_string()),
        observed: SystemTime::UNIX_EPOCH + Duration::from_secs(second),
        since: None,
    }
}

#[test]
fn every_report_a_listed_session_saved_is_handed_on_after_the_gathered_facts() {
    let gathered = vec![
        about_session("session.state", "live", 10),
        about_session("agent.report", "second", 20),
    ];
    let saved = vec![
        about_session("agent.report", "first", 10),
        about_session("agent.report", "second", 20),
    ];
    let gatherer = GathererStub {
        facts: gathered.clone(),
    };
    let history = HistorySpy {
        history: Ok(saved.clone()),
        asked: RefCell::new(vec![]),
    };

    let (facts, failures) = FactGathererWithSessionReportsDecorator {
        gatherer: &gatherer,
        history: &history,
        reports: &|identity| identity.key == "agent.report",
    }
    .gather();

    assert_eq!(facts, [gathered.clone(), saved].concat());
    assert_eq!(failures.len(), 1);
    assert_eq!(history.asked.into_inner(), [gathered[1].identity.clone()]);
}

#[test]
fn reports_that_cannot_be_read_are_a_failure_after_the_gathered_ones() {
    let gathered = vec![about_session("agent.report", "second", 20)];
    let gatherer = GathererStub {
        facts: gathered.clone(),
    };
    let history = HistorySpy {
        history: Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unavailable,
            message: "saved facts: disk gone".to_string(),
        }),
        asked: RefCell::new(vec![]),
    };

    let (facts, failures) = FactGathererWithSessionReportsDecorator {
        gatherer: &gatherer,
        history: &history,
        reports: &|identity| identity.key == "agent.report",
    }
    .gather();

    assert_eq!(facts, gathered);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.to_string())
            .collect::<Vec<_>>(),
        ["git.branch: not a repository", "saved facts: disk gone"]
    );
}
