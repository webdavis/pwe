use environment::{FailureKind, InspectionFailure};

pub const COMMAND: &[&str] = &[
    "/usr/bin/env",
    "LC_ALL=C",
    "TZ=UTC",
    "/bin/ps",
    "-A",
    "-o",
    "pid=,lstart=",
];

pub fn processes(answer: &str) -> Result<Vec<(u64, &str)>, InspectionFailure> {
    let running: Vec<(u64, &str)> = answer.lines().filter_map(process).collect();
    if running.is_empty() {
        return Err(InspectionFailure {
            identity: None,
            kind: FailureKind::Unreadable,
            message: "ps: unreadable answer".to_string(),
        });
    }
    Ok(running)
}

fn process(line: &str) -> Option<(u64, &str)> {
    let (pid, started) = line.trim().split_once(' ')?;
    Some((pid.parse().ok()?, started.trim()))
}
