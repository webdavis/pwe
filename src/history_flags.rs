use crate::command::Answer;
use crate::printable::printable;
use crate::time_argument::time_argument;
use std::time::SystemTime;

pub struct HistoryFlags {
    pub since: SystemTime,
    pub until: SystemTime,
    pub json: bool,
}

pub fn history_flags(
    command: &str,
    flags: &[&str],
    now: SystemTime,
) -> Option<Result<HistoryFlags, Answer>> {
    let mut read = HistoryFlags {
        since: SystemTime::UNIX_EPOCH,
        until: now,
        json: false,
    };
    for flag in flags.chunks(2) {
        let (edge, time) = match flag {
            ["--since", time] => (&mut read.since, time),
            ["--until", time] => (&mut read.until, time),
            ["--output", "json"] => {
                read.json = true;
                continue;
            }
            _ => return None,
        };
        match time_argument(time, now) {
            Some(time) => *edge = time,
            None => return Some(Err(not_a_time(command, time))),
        }
    }
    if read.since > read.until {
        return Some(Err(Answer::usage_failure(format!(
            "pwe: {command} --since is later than --until\n"
        ))));
    }
    Some(Ok(read))
}

fn not_a_time(command: &str, text: &str) -> Answer {
    Answer::usage_failure(format!(
        concat!(
            "pwe: {} cannot read \"{}\" as a time\n",
            "Write an exact time like 2026-12-19T14:00:00Z, ",
            "or how long ago like 30s, 10m, 3h, 2d or 1w\n"
        ),
        command,
        printable(text)
    ))
}
