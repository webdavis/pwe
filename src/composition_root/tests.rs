use super::{CompositionRoot, GITHUB_ASKED_EVERY};
use crate::app_kit_clipboard_reader::AppKitClipboardReader;
use crate::command::Answer;
use crate::private_pasteboard::PrivatePasteboard;
use crate::statusbar::plain::plain;
use environment::{CommandConversation, CommandRunner, FailureKind, FileReader, SourceFailure};
use fact_gatherers::FailureLog;
use service::Trigger;
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

struct RunnerStub {
    answers: Mutex<HashMap<&'static str, Result<String, SourceFailure>>>,
}

impl RunnerStub {
    fn answers(&self, command: &'static str, answer: Result<&str, &str>) {
        let answer = answer.map(str::to_string).map_err(|message| SourceFailure {
            kind: FailureKind::Refused,
            message: message.to_string(),
        });
        self.answers.lock().unwrap().insert(command, answer);
    }
}

impl CommandRunner for RunnerStub {
    fn run(&self, words: &[&str]) -> Result<String, SourceFailure> {
        self.answers
            .lock()
            .unwrap()
            .iter()
            .filter(|(command, _)| {
                let command: Vec<&str> = command.split(' ').collect();
                words.starts_with(&command)
            })
            .max_by_key(|(command, _)| command.len())
            .map(|(_, answer)| answer.clone())
            .unwrap_or_else(|| {
                Err(SourceFailure {
                    kind: FailureKind::Unavailable,
                    message: format!("{}: not installed", words[0]),
                })
            })
    }
}

struct ReaderStub {
    files: Mutex<HashMap<PathBuf, Result<Vec<u8>, SourceFailure>>>,
    read_from: Mutex<Vec<u64>>,
}

impl FileReader for ReaderStub {
    fn entries(&self, folder: &Path) -> Result<Vec<String>, SourceFailure> {
        let mut names: Vec<String> = self
            .files
            .lock()
            .unwrap()
            .keys()
            .filter(|file| file.parent() == Some(folder))
            .filter_map(|file| Some(file.file_name()?.to_string_lossy().into_owned()))
            .collect();
        names.sort();
        Ok(names)
    }

    fn read_from(&self, file: &Path, offset: u64) -> Result<Vec<u8>, SourceFailure> {
        self.read_from.lock().unwrap().push(offset);
        let content = self.files.lock().unwrap()[file].clone()?;
        Ok(content[offset as usize..].to_vec())
    }
}

struct ConversationStub {
    answer: Mutex<Result<Vec<String>, SourceFailure>>,
    asked: Mutex<usize>,
}

impl ConversationStub {
    fn answers(&self, answer: Result<&[&str], &str>) {
        *self.answer.lock().unwrap() = answer
            .map(|lines| lines.iter().map(|line| line.to_string()).collect())
            .map_err(|message| SourceFailure {
                kind: FailureKind::Unavailable,
                message: message.to_string(),
            });
    }
}

impl CommandConversation for ConversationStub {
    fn converse(
        &self,
        _words: &[&str],
        _said: &[&str],
        _heard_enough: &dyn Fn(&[String]) -> bool,
        _within: Duration,
    ) -> Result<Vec<String>, SourceFailure> {
        *self.asked.lock().unwrap() += 1;
        self.answer.lock().unwrap().clone()
    }
}

struct LogSpy {
    written: Mutex<Vec<String>>,
}

impl FailureLog for LogSpy {
    fn write(&self, failures: &[Box<dyn Error>]) {
        self.written
            .lock()
            .unwrap()
            .extend(failures.iter().map(|failure| failure.to_string()));
    }
}

struct TriggerThatFires {
    left: Mutex<usize>,
    clock: Arc<Mutex<SystemTime>>,
    moves_clock: Duration,
}

impl Trigger for TriggerThatFires {
    fn fired(&self) -> bool {
        let mut left = self.left.lock().unwrap();
        let fires = *left > 0;
        *left = left.saturating_sub(1);
        if fires {
            *self.clock.lock().unwrap() += self.moves_clock;
        }
        fires
    }
}

struct Outside {
    runner: RunnerStub,
    conversation: ConversationStub,
    reader: ReaderStub,
    log: LogSpy,
    state: Option<PathBuf>,
    firings: usize,
    cannot_watch: bool,
    clock: Arc<Mutex<SystemTime>>,
    interval_moves_clock: Option<(Duration, Duration)>,
}

impl Outside {
    fn new(test: &str) -> Self {
        let state = std::env::temp_dir().join(format!("pwe-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&state);
        Self {
            runner: RunnerStub {
                answers: Mutex::new(HashMap::new()),
            },
            conversation: ConversationStub {
                answer: Mutex::new(Err(SourceFailure {
                    kind: FailureKind::Unavailable,
                    message: "codex: not installed".to_string(),
                })),
                asked: Mutex::new(0),
            },
            reader: ReaderStub {
                files: Mutex::new(HashMap::new()),
                read_from: Mutex::new(vec![]),
            },
            log: LogSpy {
                written: Mutex::new(vec![]),
            },
            state: Some(state),
            firings: 0,
            cannot_watch: false,
            clock: Arc::new(Mutex::new(now())),
            interval_moves_clock: None,
        }
    }

    fn run(&self, words: &[&str]) -> Answer {
        let arguments: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        CompositionRoot {
            runner: &self.runner,
            conversation: &self.conversation,
            reader: &self.reader,
            clipboard: &AppKitClipboardReader,
            current_time: &|| *self.clock.lock().unwrap(),
            log: &self.log,
            file_change_trigger: &|_| {
                if self.cannot_watch {
                    return Err("cannot watch the journals".into());
                }
                Ok(Box::new(TriggerThatFires {
                    left: Mutex::new(self.firings),
                    clock: self.clock.clone(),
                    moves_clock: Duration::ZERO,
                }))
            },
            interval_trigger: &|interval| {
                Box::new(TriggerThatFires {
                    left: Mutex::new(self.firings),
                    clock: self.clock.clone(),
                    moves_clock: match self.interval_moves_clock {
                        Some((moving, by)) if moving == interval => by,
                        _ => Duration::ZERO,
                    },
                })
            },
            pwe: Err(std::io::Error::other("where pwe is installed is not known")),
            home: None,
            folder: Ok(PathBuf::from("/work")),
            xdg_state_home: self.state.clone().map(PathBuf::into_os_string),
            rex_block: None,
            rex_bin_dir: None,
            process_id: 777,
        }
        .run(&arguments)
    }
}

impl Drop for Outside {
    fn drop(&mut self) {
        if let Some(state) = &self.state {
            let _ = std::fs::remove_dir_all(state);
        }
    }
}

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_765_670_500)
}

const BRANCH_MAIN: &str = concat!(
    r#"{"subject":{"type":"folder","path":"/work"},"key":"git.branch","value":"main","#,
    r#""observed_ms":1765670500000}"#
);

#[test]
fn env_list_prints_what_this_machine_says_now_and_saves_it() {
    let outside = Outside::new("list-saves");
    outside.runner.answers("git", Ok("main\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);
    let history = outside.run(&["env", "history", "--output", "json"]);

    assert!(listed.output.contains(BRANCH_MAIN), "{}", listed.output);
    assert_eq!(
        history.output,
        concat!(
            r#"{"version":1,"history":[{"subject":{"type":"folder","path":"/work"},"#,
            r#""key":"git.branch","value":"main","since_ms":1765670500000,"#,
            r#""observed_ms":1765670500000}]}"#,
            "\n"
        )
    );
}

#[test]
fn env_list_shows_what_it_remembers_and_the_failure_when_a_source_fails() {
    let outside = Outside::new("list-falls-back");
    outside.runner.answers("git", Ok("main\n"));
    outside.run(&["env", "list", "--output", "json"]);
    outside.runner.answers("git", Err("git: not a repository"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed.output.contains(concat!(
            r#""key":"git.branch","value":"main","since_ms":1765670500000,"#,
            r#""observed_ms":1765670500000}"#
        )),
        "{}",
        listed.output
    );
    assert!(
        listed
            .output
            .contains(r#"{"message":"git.branch: git: not a repository"}"#),
        "{}",
        listed.output
    );
    assert!(
        listed
            .error
            .contains("pwe: git.branch: git: not a repository\n"),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn env_list_still_shows_a_fact_it_could_not_save_and_says_so() {
    let mut outside = Outside::new("list-cannot-save");
    outside.state = None;
    outside.runner.answers("git", Ok("main\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(listed.output.contains(BRANCH_MAIN), "{}", listed.output);
    assert!(
        listed
            .error
            .contains("pwe: not saved: saved facts: no folder to keep them in\n"),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn env_list_says_when_the_background_service_has_never_run() {
    let outside = Outside::new("env-service-never-ran");
    outside.runner.answers("git", Ok("main\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(listed.output.contains(BRANCH_MAIN), "{}", listed.output);
    assert!(
        listed.error.contains(concat!(
            "pwe: the background service has never run: ",
            "pull requests and agent processes are not being refreshed\n"
        )),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn env_list_says_the_background_service_is_not_running_when_it_stopped_more_than_a_day_ago() {
    let outside = Outside::new("env-service-stopped-long-ago");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(2 * 24 * 60 * 60);
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -A",
        Ok("  361 Thu Apr  1 07:48:40 1976    \n"),
    );

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed.error.contains(concat!(
            "pwe: the background service is not running: ",
            "pull requests and agent processes are not being refreshed\n"
        )),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn env_list_says_when_pull_requests_were_not_refreshed() {
    let outside = Outside::new("env-pull-requests-stale");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -A",
        Ok("  777 Fri Dec 18 07:30:51 2026    \n"),
    );
    outside.runner.answers(
        "gh",
        Ok(concat!(
            r#"{"data":{"#,
            r#""mine":{"issueCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]},"#,
            r#""reviewing":{"issueCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}"#
        )),
    );
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(12 * 60);
    outside.runner.answers("gh", Err("gh: no network"));
    outside.run(&["service", "run"]);

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed
            .error
            .contains("pwe: pull requests were last refreshed 12m ago\n"),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

const ONE_PULL_REQUEST: &str = concat!(
    r#"{"data":{"mine":{"issueCount":1,"pageInfo":{"hasNextPage":false},"nodes":[{"#,
    r#""repository":{"nameWithOwner":"example-owner/lantern"},"number":7,"#,
    r#""title":"Add a lamp to the porch","#,
    r#""url":"https://github.com/example-owner/lantern/pull/7","#,
    r#""state":"OPEN","isDraft":false,"reviewDecision":null,"mergeStateStatus":"CLEAN","#,
    r#""commits":{"nodes":[{"commit":{"statusCheckRollup":null}}]}}]},"#,
    r#""reviewing":{"issueCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}"#
);

const PULL_REQUEST_TITLE: &str = r#""key":"pull_request.title","value":"Add a lamp to the porch""#;

#[test]
fn env_list_fetch_remote_asks_github_itself_and_saves_what_it_got() {
    let outside = Outside::new("env-fetch-remote");
    outside.runner.answers("gh", Ok(ONE_PULL_REQUEST));

    let fetched = outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);
    outside.runner.answers("gh", Err("gh: no network"));
    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        fetched.output.contains(PULL_REQUEST_TITLE),
        "{}",
        fetched.output
    );
    assert!(
        listed.output.contains(PULL_REQUEST_TITLE),
        "{}",
        listed.output
    );
}

#[test]
fn env_list_fetch_remote_shows_no_old_pull_requests_when_github_fails() {
    let outside = Outside::new("env-fetch-remote-fails");
    outside.runner.answers("gh", Ok(ONE_PULL_REQUEST));
    outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);
    outside.runner.answers("gh", Err("gh: no network"));

    let fetched = outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);

    assert!(
        !fetched.output.contains(PULL_REQUEST_TITLE),
        "{}",
        fetched.output
    );
    assert!(
        fetched.error.contains("gh: no network"),
        "{}",
        fetched.error
    );
    assert_eq!(fetched.exit_code, 1);
}

#[test]
fn env_list_fetch_remote_does_not_say_pull_requests_were_not_refreshed() {
    let outside = Outside::new("env-fetch-remote-refreshed");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -A",
        Ok("  777 Fri Dec 18 07:30:51 2026    \n"),
    );
    outside.runner.answers("gh", Ok(ONE_PULL_REQUEST));
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(12 * 60);

    let fetched = outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);

    assert!(
        !fetched.error.contains("pull requests were last refreshed"),
        "{}",
        fetched.error
    );
}

#[test]
fn env_list_fetch_remote_shows_each_fact_once() {
    let outside = Outside::new("env-fetch-remote-once");
    outside.runner.answers("gh", Ok(ONE_PULL_REQUEST));

    let fetched = outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);

    let json: serde_json::Value = serde_json::from_str(&fetched.output).unwrap();
    let mut identities: Vec<String> = json["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fact| format!("{} {}", fact["subject"], fact["key"]))
        .collect();
    identities.sort();
    let shown_twice: Vec<&[String]> = identities
        .windows(2)
        .filter(|pair| pair[0] == pair[1])
        .collect();
    assert_eq!(shown_twice, Vec::<&[String]>::new());
}

#[test]
fn env_list_fetch_remote_says_only_that_github_failed_when_it_fails() {
    let outside = Outside::new("env-fetch-remote-github-fails");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -A",
        Ok("  777 Fri Dec 18 07:30:51 2026    \n"),
    );
    outside.runner.answers("gh", Ok(ONE_PULL_REQUEST));
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(12 * 60);
    outside.runner.answers("gh", Err("gh: no network"));

    let fetched = outside.run(&["env", "list", "--fetch-remote", "--output", "json"]);

    assert!(
        fetched.error.contains("gh: no network"),
        "{}",
        fetched.error
    );
    assert!(
        !fetched
            .error
            .lines()
            .any(|line| line.starts_with("pwe: pull requests")),
        "{}",
        fetched.error
    );
}

#[test]
fn service_run_records_what_the_journals_report_for_env_list_to_show() {
    let outside = Outside::new("service-records");
    let journal = outside
        .state
        .as_deref()
        .unwrap()
        .join("pwe/journal/omp-01a2.jsonl");
    outside.reader.files.lock().unwrap().insert(
        journal,
        Ok(include_bytes!("../../contract/omp-events.jsonl").to_vec()),
    );

    let ran = outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert_eq!(ran.exit_code, 0);
    assert!(
        listed.output.contains(concat!(
            r#"{"subject":{"type":"session","harness":"omp","session":"01b7"},"#,
            r#""key":"session.state","#
        )),
        "{}",
        listed.output
    );
}

#[test]
fn service_run_saves_the_process_it_runs_in() {
    let outside = Outside::new("service-process");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"machine"},"key":"service.process","#,
            r#""value":{"pid":777,"started":"Fri Dec 18 07:30:51 2026"}"#
        )),
        "{listed}"
    );
}

#[test]
fn service_run_saves_its_process_again_each_round_so_it_is_still_shown_after_a_day() {
    let mut outside = Outside::new("service-process-each-round");
    outside.firings = 1;
    outside.interval_moves_clock =
        Some((GITHUB_ASKED_EVERY, Duration::from_secs(2 * 24 * 60 * 60)));
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(listed.contains(r#""key":"service.process""#), "{listed}");
}

const OMP_USAGE: &str = concat!(
    r#"{"generatedAt":1765670500000,"reports":[{"provider":"anthropic","#,
    r#""fetchedAt":1765670460000,"limits":[{"id":"anthropic:5h","#,
    r#""scope":{"provider":"anthropic","windowId":"5h","shared":true},"#,
    r#""window":{"id":"5h","label":"5 Hour"},"#,
    r#""amount":{"used":42,"limit":100,"usedFraction":0.42,"unit":"percent"},"status":"ok"}],"#,
    r#""metadata":{"email":"me@example.com","credentialId":1}}],"#,
    r#""accountsWithoutUsage":[],"disabledCredentials":[]}"#
);

#[test]
fn service_run_saves_the_usage_omp_reports_for_env_list_to_show() {
    let outside = Outside::new("service-usage");
    outside.runner.answers("omp usage --json", Ok(OMP_USAGE));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"anthropic","account":"me@example.com"},"#,
            r#""key":"quota.5h","value":{"used_percent":42},"#,
            r#""since_ms":1765670460000,"observed_ms":1765670460000}"#
        )),
        "{listed}"
    );
}

#[test]
fn statusbar_shows_the_usage_the_service_read_from_omp() {
    let outside = Outside::new("statusbar-usage-from-omp");
    outside.runner.answers("omp usage --json", Ok(OMP_USAGE));

    outside.run(&["service", "run"]);
    let row = plain(&outside.run(&["statusbar"]).output);

    assert!(row.contains("Claude 5h ━━╸━━━ 42%"), "{row}");
}

#[test]
fn service_run_logs_that_omp_could_not_say_the_usage() {
    let outside = Outside::new("service-usage-fails");
    outside
        .runner
        .answers("omp usage --json", Err("omp: auth broker request failed"));

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written.contains(&"omp: auth broker request failed".to_string()),
        "{written:?}"
    );
}

const CODEX_USAGE: &[&str] = &[
    r#"{"id":0,"result":{"userAgent":"codex"}}"#,
    concat!(
        r#"{"id":1,"result":{"account":{"type":"chatgpt","email":"me@example.com","#,
        r#""planType":"pro","workspaceName":null},"requiresOpenaiAuth":true}}"#
    ),
    concat!(
        r#"{"id":2,"result":{"rateLimits":{"limitId":"codex","limitName":null,"#,
        r#""primary":{"usedPercent":31,"windowDurationMins":300,"resetsAt":1765674000},"#,
        r#""secondary":null,"planType":"pro"},"accountId":"acct-0002"}}"#
    ),
];

#[test]
fn service_run_saves_the_usage_codex_reports_when_omp_fails_and_logs_the_failure_of_omp() {
    let outside = Outside::new("codex-usage-when-omp-fails");
    outside
        .runner
        .answers("omp usage --json", Err("omp: auth broker request failed"));
    outside.conversation.answers(Ok(CODEX_USAGE));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"openai-codex","account":"me@example.com"},"#,
            r#""key":"quota.5h","#,
            r#""value":{"duration_ms":18000000,"resets_at_ms":1765674000000,"used_percent":31},"#,
            r#""since_ms":1765670500000,"observed_ms":1765670500000}"#
        )),
        "{listed}"
    );
    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written.contains(&"omp: auth broker request failed".to_string()),
        "{written:?}"
    );
}

#[test]
fn service_run_does_not_ask_codex_when_omp_gave_codex_usage_whatever_failed_for_another_provider() {
    let outside = Outside::new("codex-not-asked");
    outside.runner.answers(
        "omp usage --json",
        Ok(include_str!("../../contract/omp-usage-answer.json")),
    );
    outside.conversation.answers(Ok(CODEX_USAGE));

    outside.run(&["service", "run"]);

    assert_eq!(*outside.conversation.asked.lock().unwrap(), 0);
}

#[test]
fn service_run_saves_the_usage_codex_reports_beside_claude_usage_when_omp_lists_no_codex_account() {
    let outside = Outside::new("codex-when-omp-lists-none");
    outside.runner.answers("omp usage --json", Ok(OMP_USAGE));
    outside.conversation.answers(Ok(CODEX_USAGE));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"anthropic","account":"me@example.com"},"#,
            r#""key":"quota.5h","value":{"used_percent":42},"#,
            r#""since_ms":1765670460000,"observed_ms":1765670460000}"#
        )),
        "{listed}"
    );
    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"openai-codex","account":"me@example.com"},"#,
            r#""key":"quota.5h","#
        )),
        "{listed}"
    );
}

#[test]
fn service_run_logs_both_failures_and_the_saved_usage_still_shows_when_omp_and_codex_fail() {
    let outside = Outside::new("codex-and-omp-fail");
    outside
        .runner
        .answers("omp usage --json", Err("omp: auth broker request failed"));
    outside.conversation.answers(Ok(CODEX_USAGE));
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(3_600);
    outside
        .conversation
        .answers(Err("codex: no answer within 10s"));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;
    let row = plain(&outside.run(&["statusbar"]).output);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written.contains(&"omp: auth broker request failed".to_string()),
        "{written:?}"
    );
    assert!(
        written.contains(&"codex: no answer within 10s".to_string()),
        "{written:?}"
    );
    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"openai-codex","account":"me@example.com"},"#,
            r#""key":"quota.5h","#,
            r#""value":{"duration_ms":18000000,"resets_at_ms":1765674000000,"used_percent":31},"#,
            r#""since_ms":1765670500000,"observed_ms":1765670500000}"#
        )),
        "{listed}"
    );
    assert!(row.contains("Codex 5h stale 1h"), "{row}");
}

#[test]
fn env_list_and_statusbar_still_show_the_saved_usage_with_its_age_when_omp_fails() {
    let outside = Outside::new("saved-usage-when-omp-fails");
    outside.runner.answers("omp usage --json", Ok(OMP_USAGE));
    outside.run(&["service", "run"]);
    *outside.clock.lock().unwrap() += Duration::from_secs(3_600);
    outside
        .runner
        .answers("omp usage --json", Err("omp: auth broker request failed"));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;
    let row = plain(&outside.run(&["statusbar"]).output);

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"account","provider":"anthropic","account":"me@example.com"},"#,
            r#""key":"quota.5h","value":{"used_percent":42},"#,
            r#""since_ms":1765670460000,"observed_ms":1765670460000}"#
        )),
        "{listed}"
    );
    assert!(row.contains("Claude 5h stale 1h"), "{row}");
}

#[test]
fn service_run_logs_an_account_omp_has_no_usage_for() {
    let outside = Outside::new("service-usage-missing");
    outside.runner.answers(
        "omp usage --json",
        Ok(include_str!("../../contract/omp-usage-answer.json")),
    );

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written.contains(
            &"omp usage --json: no usage for the anthropic account other@example.com".to_string()
        ),
        "{written:?}"
    );
}

#[test]
fn service_run_logs_a_source_that_fails() {
    let outside = Outside::new("service-logs");
    outside.runner.answers("gh", Err("gh: no token"));

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().join("\n");
    assert!(written.contains("gh: no token"), "{written}");
}

#[test]
fn rex_get_config_prints_the_config_rex_loads() {
    let outside = Outside::new("rex-config");

    let root = CompositionRoot {
        pwe: Ok(PathBuf::from("/opt/pwe/pwe")),
        ..outside.root()
    };

    let config = root.run(&["rex".to_string(), "get".to_string(), "config".to_string()]);

    assert!(
        config
            .output
            .ends_with(include_str!("../../rex/config.lua")),
        "{}",
        config.output
    );
    assert_eq!(config.exit_code, 0);
}

#[test]
fn agent_list_lists_no_agents_when_nothing_has_reported() {
    let outside = Outside::new("agents-none");

    let listed = outside.run(&["agent", "list"]);

    assert_eq!(
        listed,
        Answer {
            output: String::new(),
            error: concat!(
                "pwe: the background service has never run: ",
                "pull requests and agent processes are not being refreshed\n"
            )
            .to_string(),
            exit_code: 1,
        }
    );
}

#[test]
fn service_run_records_until_stopped() {
    let outside = Outside::new("service-stops");

    let ran = outside.run(&["service", "run"]);

    assert_eq!(ran, Answer::success(String::new()));
}

#[test]
fn service_run_saves_what_the_journals_report() {
    let outside = Outside::new("service-saves");
    let journal = outside
        .state
        .as_deref()
        .unwrap()
        .join("pwe/journal/omp-01a2.jsonl");
    outside.reader.files.lock().unwrap().insert(
        journal,
        Ok(include_bytes!("../../contract/omp-events.jsonl").to_vec()),
    );

    outside.run(&["service", "run"]);
    let history = outside.run(&["env", "history", "--output", "json"]);

    assert!(
        history.output.contains(concat!(
            r#"{"subject":{"type":"session","harness":"omp","session":"01a2"},"#,
            r#""key":"session.state","#
        )),
        "{}",
        history.output
    );
}

impl Outside {
    fn root(&self) -> CompositionRoot<'_> {
        CompositionRoot {
            runner: &self.runner,
            reader: &self.reader,
            current_time: &now,
            log: &self.log,
            file_change_trigger: &|_| {
                Ok(Box::new(TriggerThatFires {
                    left: Mutex::new(0),
                    clock: Arc::new(Mutex::new(now())),
                    moves_clock: Duration::ZERO,
                }))
            },
            interval_trigger: &|_| {
                Box::new(TriggerThatFires {
                    left: Mutex::new(0),
                    clock: Arc::new(Mutex::new(now())),
                    moves_clock: Duration::ZERO,
                })
            },
            pwe: Err(std::io::Error::other("where pwe is installed is not known")),
            home: None,
            folder: Ok(PathBuf::from("/work")),
            xdg_state_home: self.state.clone().map(PathBuf::into_os_string),
            rex_block: None,
            rex_bin_dir: None,
            process_id: 777,
            clipboard: &AppKitClipboardReader,
            conversation: &self.conversation,
        }
    }
}

#[test]
fn service_get_launch_agent_runs_this_pwe_and_logs_in_the_home_folder() {
    let outside = Outside::new("launch-agent");
    let root = CompositionRoot {
        pwe: Ok(PathBuf::from("/opt/pwe/pwe")),
        home: Some(PathBuf::from("/Users/me")),
        ..outside.root()
    };

    let printed = root.run(&[
        "service".to_string(),
        "get".to_string(),
        "launch-agent".to_string(),
    ]);

    assert!(
        printed.output.contains("<string>/opt/pwe/pwe</string>"),
        "{}",
        printed.output
    );
    assert!(
        printed
            .output
            .contains("<string>/Users/me/Library/Logs/pwe-service.log</string>"),
        "{}",
        printed.output
    );
}

#[test]
fn env_list_keeps_no_facts_under_a_state_home_that_is_not_absolute() {
    let outside = Outside::new("relative-state");
    outside.runner.answers("git", Ok("main\n"));
    let root = CompositionRoot {
        xdg_state_home: Some("relative-state-home".into()),
        ..outside.root()
    };

    let listed = root.run(&[
        "env".to_string(),
        "list".to_string(),
        "--output".to_string(),
        "json".to_string(),
    ]);

    assert!(
        listed
            .error
            .contains("pwe: not saved: saved facts: no folder to keep them in\n"),
        "{}",
        listed.error
    );
}

#[test]
fn env_list_lists_this_machines_memory_and_swap() {
    let outside = Outside::new("memory-swap");
    outside.runner.answers(
        "memory_pressure",
        Ok(concat!(
            "The system has 17179869184 (1048576 pages with a page size of 16384).\n",
            "Pages active: 10\n",
            "Pages wired down: 20\n",
            "Pages used by compressor: 30\n",
            "System-wide memory free percentage: 40%\n"
        )),
    );
    outside.runner.answers(
        "sysctl",
        Ok("total = 2048.00M  used = 1024.00M  free = 1024.00M  (encrypted)\n"),
    );

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed
            .output
            .contains(r#"{"subject":{"type":"machine"},"key":"machine.memory","value":{"#),
        "{}",
        listed.output
    );
    assert!(
        listed
            .output
            .contains(r#"{"subject":{"type":"machine"},"key":"machine.swap","value":{"#),
        "{}",
        listed.output
    );
}

#[test]
fn env_list_lists_this_machines_load() {
    let outside = Outside::new("load");
    outside
        .runner
        .answers("sysctl", Ok("{ 6.66 10.09 24.89 }\n10\n"));

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed
            .output
            .contains(r#"{"subject":{"type":"machine"},"key":"machine.load","value":{"#),
        "{}",
        listed.output
    );
}

#[test]
fn env_list_lists_this_machines_storage() {
    let outside = Outside::new("storage");
    outside.runner.answers(
        "df",
        Ok(concat!(
            "Filesystem     1K-blocks      Used Available Use% Mounted on\n",
            "/dev/disk3s5   971298980 452333836 518965144  47% /System/Volumes/Data\n"
        )),
    );

    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed
            .output
            .contains(r#"{"subject":{"type":"machine"},"key":"machine.storage","value":{"#),
        "{}",
        listed.output
    );
}

const REX_APP_SETTINGS_THAT_NAME_NO_SESSIONS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<plist version=\"1.0\">\n",
    "<dict>\n",
    "\t<key>rex.agents.names-sessions</key>\n",
    "\t<false/>\n",
    "</dict>\n",
    "</plist>\n"
);

#[test]
fn rex_session_start_prints_the_text_rex_gives_the_agent() {
    let outside = Outside::new("rex-session-start");
    outside
        .runner
        .answers("defaults", Ok(REX_APP_SETTINGS_THAT_NAME_NO_SESSIONS));
    outside.runner.answers("rex", Ok("Be kind.\n"));
    let root = CompositionRoot {
        rex_block: Some("block-1".into()),
        ..outside.root()
    };

    let printed = root.run(&[
        "rex".to_string(),
        "session-start".to_string(),
        "--agent".to_string(),
        "omp".to_string(),
    ]);

    assert_eq!(printed, Answer::success("Be kind.\n".to_string()));
}

#[test]
fn rex_session_start_runs_the_rex_in_rex_bin_dir() {
    let outside = Outside::new("rex-bin-dir");
    outside
        .runner
        .answers("defaults", Ok(REX_APP_SETTINGS_THAT_NAME_NO_SESSIONS));
    outside
        .runner
        .answers("/opt/rex/bin/rex", Ok("From the bin dir.\n"));
    let root = CompositionRoot {
        rex_block: Some("block-1".into()),
        rex_bin_dir: Some("/opt/rex/bin".into()),
        ..outside.root()
    };

    let printed = root.run(&[
        "rex".to_string(),
        "session-start".to_string(),
        "--agent".to_string(),
        "omp".to_string(),
    ]);

    assert_eq!(printed, Answer::success("From the bin dir.\n".to_string()));
}

#[test]
fn rex_session_start_gives_no_text_outside_rex() {
    let outside = Outside::new("rex-outside");
    outside
        .runner
        .answers("defaults", Ok(REX_APP_SETTINGS_THAT_NAME_NO_SESSIONS));
    outside.runner.answers("rex", Ok("Be kind.\n"));

    let printed = outside.run(&["rex", "session-start", "--agent", "omp"]);

    assert_eq!(printed, Answer::success(String::new()));
}

#[test]
fn agent_list_lists_a_working_agent_the_service_recorded() {
    let outside = Outside::new("agents-working");
    let journal = outside
        .state
        .as_deref()
        .unwrap()
        .join("pwe/journal/omp-01a2.jsonl");
    outside.reader.files.lock().unwrap().insert(
        journal,
        Ok(concat!(
            r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","session":"01a2","#,
            r#""event":"session_start","folder":"/work","#,
            r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
            "\n",
            r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","session":"01a2","#,
            r#""event":"agent_start"}"#,
            "\n"
        )
        .as_bytes()
        .to_vec()),
    );

    outside.run(&["service", "run"]);
    let listed = outside.run(&["agent", "list"]);

    assert!(listed.output.contains("working"), "{}", listed.output);
}

#[test]
fn env_list_lists_the_pull_requests_the_service_saved() {
    let outside = Outside::new("pull-requests");
    outside.runner.answers(
        "gh",
        Ok(include_str!(
            "../../engines/environment-fact-mappers/src/github_pull_request_fact_mapper/pull_requests.json"
        )),
    );

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]);

    assert!(
        listed.output.contains(
            r#"{"subject":{"type":"pull_request","repository":"example-owner/lantern","number":25},"#
        ),
        "{}",
        listed.output
    );
}

#[test]
fn service_run_asks_github_again_every_15_seconds() {
    static ASKED: Mutex<Vec<Duration>> = Mutex::new(vec![]);
    let outside = Outside::new("github-interval");
    let root = CompositionRoot {
        interval_trigger: &|interval| {
            ASKED.lock().unwrap().push(interval);
            Box::new(TriggerThatFires {
                left: Mutex::new(0),
                clock: Arc::new(Mutex::new(now())),
                moves_clock: Duration::ZERO,
            })
        },
        ..outside.root()
    };

    root.run(&["service".to_string(), "run".to_string()]);

    let asked = ASKED.lock().unwrap();
    assert!(asked.contains(&Duration::from_secs(15)), "{asked:?}");
}

#[test]
fn service_run_reads_the_journals_as_soon_as_their_folder_changes() {
    static WATCHED: Mutex<Vec<Option<PathBuf>>> = Mutex::new(vec![]);
    let outside = Outside::new("journal-changes");
    let root = CompositionRoot {
        file_change_trigger: &|folder| {
            WATCHED.lock().unwrap().push(folder.map(Path::to_path_buf));
            Ok(Box::new(TriggerThatFires {
                left: Mutex::new(0),
                clock: Arc::new(Mutex::new(now())),
                moves_clock: Duration::ZERO,
            }))
        },
        ..outside.root()
    };

    root.run(&["service".to_string(), "run".to_string()]);

    let journal = outside.state.as_deref().unwrap().join("pwe/journal");
    assert_eq!(*WATCHED.lock().unwrap(), vec![Some(journal)]);
}

#[test]
fn service_run_logs_that_what_the_journals_report_could_not_be_saved() {
    let outside = Outside::new("service-cannot-save");
    let state = outside.state.clone().unwrap().join("pwe");
    std::fs::create_dir_all(state.join("environment.sqlite")).unwrap();
    outside.reader.files.lock().unwrap().insert(
        state.join("journal/omp-01a2.jsonl"),
        Ok(include_bytes!("../../contract/omp-events.jsonl").to_vec()),
    );

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written
            .iter()
            .any(|failure| failure.starts_with("not saved: saved facts: ")),
        "{written:?}"
    );
}

#[test]
fn service_run_logs_a_failure_once_while_it_stays_the_same() {
    let mut outside = Outside::new("service-logs-once");
    outside.firings = 2;
    outside.runner.answers("gh", Err("gh: no token"));

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert_eq!(
        written
            .iter()
            .filter(|failure| failure.contains("gh: no token"))
            .count(),
        1,
        "{written:?}"
    );
}

#[test]
fn service_run_says_it_cannot_watch_the_journals_and_still_records_what_they_report() {
    let mut outside = Outside::new("service-cannot-watch");
    outside.cannot_watch = true;
    let journal = outside
        .state
        .as_deref()
        .unwrap()
        .join("pwe/journal/omp-01a2.jsonl");
    outside.reader.files.lock().unwrap().insert(
        journal,
        Ok(include_bytes!("../../contract/omp-events.jsonl").to_vec()),
    );

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written.contains(&"cannot watch the journals".to_string()),
        "{written:?}"
    );
    assert!(
        listed.output.contains(r#""session":"01b7"}"#),
        "{}",
        listed.output
    );
}

#[test]
fn service_run_records_the_other_journals_when_one_cannot_be_read() {
    let outside = Outside::new("service-one-unreadable");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let denied = SourceFailure {
        kind: FailureKind::Unavailable,
        message: "permission denied".to_string(),
    };
    let started = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01b7","event":"session_start","folder":"/work"}"#,
        "\n"
    );
    {
        let mut files = outside.reader.files.lock().unwrap();
        files.insert(journal.join("omp-01a2.jsonl"), Err(denied));
        files.insert(journal.join("omp-01b7.jsonl"), Ok(started.into()));
    }

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]);

    let written = outside.log.written.lock().unwrap().clone();
    assert!(
        written
            .iter()
            .any(|failure| failure.ends_with("omp-01a2.jsonl: permission denied")),
        "{written:?}"
    );
    assert!(
        listed.output.contains(r#""session":"01b7"}"#),
        "{}",
        listed.output
    );
}

#[test]
fn service_run_saves_whether_each_journal_could_be_read_and_where_reading_stopped() {
    let outside = Outside::new("service-journal-status");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let denied = SourceFailure {
        kind: FailureKind::Unavailable,
        message: "permission denied".to_string(),
    };
    let started = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01b7","event":"session_start","folder":"/work"}"#,
        "\n"
    );
    {
        let mut files = outside.reader.files.lock().unwrap();
        files.insert(journal.join("omp-01a2.jsonl"), Err(denied));
        files.insert(journal.join("omp-01b7.jsonl"), Ok(started.into()));
    }

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(r#"omp-01a2.jsonl: permission denied","state":"unreadable"}"#),
        "{listed}"
    );
    assert!(
        listed.contains(r#""session":"01b7"},"key":"journal.status","value":{"state":"readable"}"#),
        "{listed}"
    );
    assert!(
        listed.contains(&format!(
            r#""session":"01b7"}},"key":"journal.read_position","value":{{"bytes":{},"report":1}}"#,
            started.len()
        )),
        "{listed}"
    );
}

#[test]
fn service_run_started_again_reads_a_journal_from_where_the_last_run_stopped() {
    let outside = Outside::new("service-resumes");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let events = include_bytes!("../../contract/omp-events.jsonl");
    let only_01a2: Vec<u8> = events
        .split_inclusive(|byte| *byte == b'\n')
        .filter(|line| !line.windows(4).any(|part| part == b"01b7"))
        .flatten()
        .copied()
        .collect();
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(only_01a2.clone()));

    outside.run(&["service", "run"]);
    outside.run(&["service", "run"]);

    assert_eq!(
        *outside.reader.read_from.lock().unwrap(),
        vec![0, only_01a2.len() as u64]
    );
}

#[test]
fn agent_list_shows_an_agent_as_unknown_with_the_reason_after_reports_went_missing() {
    let outside = Outside::new("agent-reports-missing");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n",
        r#"{"version":1,"sequence":5,"at_ms":1765670402000,"harness":"omp","#,
        r#""session":"01a2","event":"tool_execution_start","call":"toolu_1","tool":"bash"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(reports.into()));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["agent", "list"]).output;

    assert!(
        listed.contains("unknown") && listed.contains("reports 3 to 4 were not received"),
        "{listed}"
    );
}

#[test]
fn agent_list_shows_an_agent_still_blocked_when_one_of_its_two_open_waits_ends_after_a_restart() {
    let outside = Outside::new("agent-waits-across-restart");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let opened = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n",
        r#"{"version":1,"sequence":3,"at_ms":1765670402000,"harness":"omp","#,
        r#""session":"01a2","event":"user_wait_start","reason":"approval","call":"toolu_1","tool":"bash"}"#,
        "\n",
        r#"{"version":1,"sequence":4,"at_ms":1765670403000,"harness":"omp","#,
        r#""session":"01a2","event":"user_wait_start","reason":"question","call":"toolu_2","tool":"ask"}"#,
        "\n"
    );
    let one_ended = concat!(
        r#"{"version":1,"sequence":5,"at_ms":1765670404000,"harness":"omp","#,
        r#""session":"01a2","event":"user_wait_end","reason":"question","call":"toolu_2","tool":"ask"}"#,
        "\n"
    );
    let file = journal.join("omp-01a2.jsonl");
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(file.clone(), Ok(opened.into()));
    outside.run(&["service", "run"]);
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(file, Ok([opened, one_ended].concat().into()));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["agent", "list"]).output;

    assert!(listed.contains("blocked"), "{listed}");
}

#[test]
fn agent_list_leaves_out_a_session_whose_harness_process_is_gone() {
    let outside = Outside::new("agent-process-gone");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(reports.into()));
    outside.runner.answers(
        "/usr/bin/env",
        Ok("  361 Thu Apr  1 07:48:40 1976    \n 4343 Fri Dec 18 07:30:51 2026    \n"),
    );

    outside.run(&["service", "run"]);
    outside.run(&["service", "run"]);
    let listed = outside.run(&["agent", "list"]).output;

    assert!(!listed.contains("01a2"), "{listed}");
}

#[test]
fn agent_list_says_when_the_background_service_is_not_running() {
    let outside = Outside::new("agent-service-stopped");
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -o lstart= -p 777",
        Ok("Fri Dec 18 07:30:51 2026\n"),
    );
    outside.run(&["service", "run"]);
    outside.runner.answers(
        "/usr/bin/env LC_ALL=C TZ=UTC /bin/ps -A",
        Ok("  361 Thu Apr  1 07:48:40 1976    \n"),
    );

    let listed = outside.run(&["agent", "list"]);

    assert!(
        listed.error.contains(concat!(
            "pwe: the background service is not running: ",
            "pull requests and agent processes are not being refreshed\n"
        )),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn agent_list_shows_what_a_journal_reported_without_the_service_having_run() {
    let outside = Outside::new("agent-without-service");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(reports.into()));

    let listed = outside.run(&["agent", "list"]).output;

    assert!(
        listed.contains("01a2") && listed.contains("working"),
        "{listed}"
    );
}

#[test]
fn agent_list_shows_the_later_of_two_reports_made_in_the_same_millisecond() {
    let outside = Outside::new("agent-same-millisecond");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n",
        r#"{"version":1,"sequence":3,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"user_wait_start","reason":"approval","#,
        r#""call":"toolu_1","tool":"bash"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(reports.into()));

    let read = outside.run(&["agent", "list", "--output", "json"]).output;
    let read_again_from_the_saved_facts =
        outside.run(&["agent", "list", "--output", "json"]).output;

    for listed in [read, read_again_from_the_saved_facts] {
        assert!(listed.contains(r#""state":"blocked""#), "{listed}");
    }
}

#[test]
fn env_list_shows_a_session_a_journal_reported_without_the_service_having_run() {
    let outside = Outside::new("env-without-service");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let started = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01b7","event":"session_start","folder":"/work"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01b7.jsonl"), Ok(started.into()));

    let listed = outside.run(&["env", "list", "--output", "json"]).output;

    assert!(
        listed.contains(concat!(
            r#"{"subject":{"type":"session","harness":"omp","session":"01b7"},"#,
            r#""key":"session.state","#
        )),
        "{listed}"
    );
}

#[test]
fn env_list_leaves_out_a_session_that_reported_its_end_and_env_history_keeps_it() {
    let outside = Outside::new("env-ended-leaves");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n",
        r#"{"version":1,"sequence":3,"at_ms":1765670402000,"harness":"omp","#,
        r#""session":"01a2","event":"session_shutdown"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(journal.join("omp-01a2.jsonl"), Ok(reports.into()));

    outside.run(&["service", "run"]);
    let listed = outside.run(&["env", "list", "--output", "json"]).output;
    let history = outside.run(&["env", "history", "--output", "json"]).output;

    let session = r#"{"subject":{"type":"session","harness":"omp","session":"01a2"},"#;
    assert!(!listed.contains(session), "{listed}");
    assert!(
        history.contains(&format!(
            r#"{session}"key":"session.state","value":"ended""#
        )),
        "{history}"
    );
}

#[test]
fn agent_list_still_shows_an_agent_when_its_facts_cannot_be_saved() {
    let outside = Outside::new("agent-cannot-save");
    let state = outside.state.clone().unwrap().join("pwe");
    outside.run(&["agent", "list"]);
    let saved = state.join("environment.sqlite");
    let mut read_only = std::fs::metadata(&saved).unwrap().permissions();
    read_only.set_readonly(true);
    std::fs::set_permissions(&saved, read_only).unwrap();
    let reports = concat!(
        r#"{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","#,
        r#""session":"01a2","event":"session_start","folder":"/work","#,
        r#""process":{"pid":4242,"started":"Fri Dec 18 07:30:51 2026"}}"#,
        "\n",
        r#"{"version":1,"sequence":2,"at_ms":1765670401000,"harness":"omp","#,
        r#""session":"01a2","event":"agent_start"}"#,
        "\n"
    );
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(state.join("journal/omp-01a2.jsonl"), Ok(reports.into()));

    let listed = outside.run(&["agent", "list"]);

    assert!(
        listed.output.contains("01a2") && listed.output.contains("working"),
        "{}",
        listed.output
    );
    assert!(
        listed.error.contains("pwe: not saved: "),
        "{}",
        listed.error
    );
    assert_eq!(listed.exit_code, 1);
}

#[test]
fn agent_history_tells_one_agents_story_from_its_journal() {
    let outside = Outside::new("agent-history");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    outside.reader.files.lock().unwrap().insert(
        journal.join("omp-01a2.jsonl"),
        Ok(include_bytes!("../../contract/omp-events.jsonl").to_vec()),
    );

    outside.run(&["service", "run"]);
    let told = outside.run(&["agent", "history", "01a2", "--output", "json"]);

    let json: serde_json::Value = serde_json::from_str(&told.output).unwrap();
    let states: Vec<&str> = json["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["state"].as_str().unwrap())
        .collect();
    assert_eq!(
        states,
        [
            "idle", "working", "blocked", "working", "blocked", "working", "done", "working",
            "blocked", "working", "error", "working", "idle", "ended"
        ],
        "{}",
        told.output
    );
}

#[test]
fn statusbar_prints_one_row_from_the_saved_facts() {
    let outside = Outside::new("statusbar");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    outside.reader.files.lock().unwrap().insert(
        journal.join("omp-01a2.jsonl"),
        Ok(include_bytes!("../../contract/omp-usage-events.jsonl").to_vec()),
    );
    outside.runner.answers(
        "memory_pressure",
        Ok(include_str!(
            "../../engines/environment-fact-mappers/src/machine_memory_fact_mapper/memory_pressure.txt"
        )),
    );
    outside.runner.answers(
        "sysctl -n vm.swapusage",
        Ok("total = 7168.00M  used = 5689.44M  free = 1478.56M  (encrypted)\n"),
    );
    outside
        .runner
        .answers("sysctl -n vm.loadavg", Ok("{ 6.66 10.09 24.89 }\n10\n"));
    outside.runner.answers(
        "df",
        Ok(concat!(
            "Filesystem     1K-blocks      Used Available Use% Mounted on\n",
            "/dev/disk3s5   971298980 452333836 518965144  47% /System/Volumes/Data\n"
        )),
    );

    outside.run(&["service", "run"]);
    let told = outside.run(&["statusbar"]);
    let row = plain(&told.output);

    assert_eq!(told.exit_code, 1, "{}", told.error);
    assert!(
        told.error.contains("pwe: git.branch: git: not installed\n"),
        "{}",
        told.error
    );
    assert_eq!(row.lines().count(), 1, "{row}");
    assert_eq!(row.trim_end_matches('\n').chars().count(), 196, "{row}");
    for reading in [
        "Claude 5h ━━╸━━━ 42% 1h  7d ━━━━╸━ 77% 4d",
        "Codex 5h ━━━━━━ 31% 58m",
        "RAM ━━━━╸━ 12/16G",
        "Swap 6G",
        "Disk ━━━━━━ 47% used",
        "CPU 67%",
    ] {
        assert!(row.contains(reading), "{reading} in {row}");
    }
}

#[test]
fn statusbar_detail_prints_the_row_and_the_detail_from_the_saved_facts() {
    let outside = Outside::new("statusbar-detail");
    let journal = outside.state.clone().unwrap().join("pwe/journal");
    outside.reader.files.lock().unwrap().insert(
        journal.join("omp-01a2.jsonl"),
        Ok(include_bytes!("../../contract/omp-usage-events.jsonl").to_vec()),
    );
    outside.runner.answers(
        "memory_pressure",
        Ok(include_str!(
            "../../engines/environment-fact-mappers/src/machine_memory_fact_mapper/memory_pressure.txt"
        )),
    );
    outside.runner.answers(
        "sysctl -n vm.swapusage",
        Ok("total = 7168.00M  used = 5689.44M  free = 1478.56M  (encrypted)\n"),
    );
    outside
        .runner
        .answers("sysctl -n vm.loadavg", Ok("{ 6.66 10.09 24.89 }\n10\n"));
    outside.runner.answers(
        "df",
        Ok(concat!(
            "Filesystem     1K-blocks      Used Available Use% Mounted on\n",
            "/dev/disk3s5   971298980 452333836 518965144  47% /System/Volumes/Data\n"
        )),
    );

    outside.run(&["service", "run"]);
    let told = outside.run(&["statusbar", "--detail", "--width", "150"]);
    let shown = plain(&told.output);
    let lines: Vec<&str> = shown.lines().collect();

    assert_eq!(told.exit_code, 1, "{}", told.error);
    assert!(
        told.error.contains("pwe: git.branch: git: not installed\n"),
        "{}",
        told.error
    );
    assert_eq!(lines[0].chars().count(), 150, "{shown}");
    for line in [
        "  42%  5h  resets in 1h",
        "  77%  7d  resets in 4d",
        "  31%  5h  resets in 58m",
        "Machine",
        "  47%  disk  431G of 926G used",
        "  67%  load  6.66 on 10 cores",
    ] {
        assert!(lines.contains(&line), "{line} in {shown}");
    }
}

#[test]
fn clipboard_get_kind_answers_from_a_real_pasteboard() {
    let outside = Outside::new("clipboard-kind");
    let pasteboard = PrivatePasteboard::holding(&["public.png", "public.utf8-plain-text"]);

    let answer = outside.run(&[
        "clipboard",
        "get",
        "kind",
        "--pasteboard",
        &pasteboard.name(),
    ]);

    assert_eq!(answer, Answer::success("image\n".to_string()));
}

#[test]
fn agent_history_says_why_when_the_saved_facts_cannot_be_read() {
    let mut outside = Outside::new("agent-history-unsaved");
    outside.state = None;

    let told = outside.run(&["agent", "history", "01a2"]);

    assert!(
        told.error
            .contains("pwe: saved facts: no folder to keep them in\n"),
        "{}",
        told.error
    );
    assert_eq!(told.exit_code, 1);
}

#[test]
fn rex_session_start_outside_a_rex_block_prints_nothing() {
    let outside = Outside::new("rex-session-start");

    let answer = outside.run(&["rex", "session-start", "--agent", "omp"]);

    assert_eq!(answer, Answer::success(String::new()));
}

#[test]
fn service_run_logs_a_file_among_the_journals_not_named_for_a_session() {
    let outside = Outside::new("service-unnamed-journal");
    let notes = outside.state.clone().unwrap().join("pwe/journal/notes.txt");
    outside
        .reader
        .files
        .lock()
        .unwrap()
        .insert(notes.clone(), Ok(vec![]));

    outside.run(&["service", "run"]);

    let written = outside.log.written.lock().unwrap().join("\n");
    assert!(
        written.contains(&format!("{}: not named for a session", notes.display())),
        "{written}"
    );
}
