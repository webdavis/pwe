# Environment

`pwe env list --output json` prints the facts of the owner's development environment as JSON: branches, pull requests, what each agent is running. pwe holds every rule. A tool that shows the facts, such as the omp extension, holds none.

`<Name>` is a trait. `name()` is a method or a plain function.

## Packages

| Package | Path | May use |
| --- | --- | --- |
| program | repo root | the environment packages, the agent core, `rusqlite`; `serde_json` in its tests |
| environment core | `engines/environment` | the standard library only |
| environment fact mappers | `engines/environment-fact-mappers` | the environment core, `serde_json`; the environment JSON in its tests |
| environment JSON | `engines/environment-json` | the environment core, `serde_json` |
| omp extension | `extensions/omp` | omp's extension interface |

The core's manifest lists no dependencies, so the compiler keeps every tool and format out of it: `cargo tree -p environment --edges normal` prints the core alone. The fact mappers hold how each tool answers: git, GitHub's `gh`, macOS's machine commands, the harness journal. The JSON package holds pwe's own output and how the store writes a value. The fact mappers and the JSON package do not use each other; the fact mappers' tests use the JSON package only to compare with the examples in `contract/`. The environment packages and the agent core do not use each other; the program joins them.

## The core

- `EnvironmentFact` is one thing that is true about the environment: its identity, its value, and when it was observed.
- `FactValue` is text, a number, or named pieces that are each a value, such as the bytes of memory used and in all. pwe reports the plain numbers; how to show them is the choice of whatever shows them.
- `FactIdentity` says which fact it is: the subject it is about, and its key. A `Subject` is a folder, this machine, one session of a harness, an account with an AI provider, or a pull request on GitHub, named by its repository and number. A subagent is a session of its own, with facts that name it and the session that started it. In JSON a subject names its `type` and then the parts that type has, so a reader that meets a type it does not know can tell that it does not know it.
- `<EnvironmentInspector>` answers with facts. `inspect()` is its only method and returns an `Inspection`: the facts, and each failure that kept a fact from being read. A failure carries its kind, its message and the identity of the fact it could not read, so a reader can show that fact as unknown instead of showing nothing. A failure that is about no one fact, such as saved facts that could not be read, carries only its kind and its message. Everything that wants facts asks one, and never learns where they came from.
- `<EnvironmentClient>` reaches one outside source. `fetch()` returns that source's raw answer, or a `SourceFailure`: its kind and its message. What to ask is fixed when the client is built.
- `<EnvironmentFactMapper>` is one question, such as the current git branch, in one file of the fact mappers package: `sole_identity()`, the identity of the one fact it reads if it reads exactly one, and `map()`, from the raw answer to an `Inspection`. Nothing else learns the shape of a tool's output. A fact mapper over a command owns that command: `with_client()` returns the fact mapper with the `CommandEnvironmentClient` that asks it, so `main.rs` cannot pair a fact mapper with another's command.
- `CommandEnvironmentClient` runs one command through `<CommandRunner>`. `JournalEnvironmentClient` reads every journal in a folder through `<FileReader>` and returns the whole lines it has not returned before. A line still being written waits for the next fetch. When one journal cannot be read, the fetch fails and names it, and no line of the others is passed over. `<FileReader>` and `<CommandRunner>` are the readers every source shares; the owner settled these names over `<Disk>` and `<Programs>`. Both, and `<FactStore>` and `<FactHistory>`, fail with a `SourceFailure`, so the implementation that knows what went wrong chooses the kind.
- `encode()`, in the JSON package, is a plain function from an `Inspection` to JSON, and `encode_history()` from saved facts to JSON. `encode_value()` and `decode_value()` write and read one value, and `encode_subject()` and `decode_subject()` one subject, which is how the store keeps them.
- `to_milliseconds()` and `from_milliseconds()` are the one conversion between a time and its milliseconds since 1970, used by the JSON, the journal lines and the store.
- `SavedFact` is a value a fact held: its identity, the value, since when, and when it was last observed.
- `<FactStore>` keeps saved facts. `retrieve()` returns the newest for each identity. `insert()` is handed a function from the newest saved facts to the changes, a value that began or a saved value observed again; it reads the newest saved facts, asks the function and writes its changes inside one write transaction, so two writers at once never both record that one value began. `<FactHistory>` returns the saved facts since a given time.
- `FactCachePolicy` says whether a saved fact is still fresh enough to show: it holds the greatest age allowed, counted from when the fact was last observed. `ONE_DAY` is the policy for every saved fact but a pull request's; `FIVE_MINUTES` is a pull request's.

Six inspectors implement `<EnvironmentInspector>`:

| Inspector | Built from | What `inspect()` does |
| --- | --- | --- |
| `ExternalEnvironmentInspector` | a client, a fact mapper, the current time as a function | Fetches, then has the fact mapper map the answer. A fetch that fails is reported with the fact the fact mapper names. |
| `LocalEnvironmentInspector` | a store, a policy, the current time as a function | Returns the saved facts the policy allows, each observed when it was last seen. `save()` is handed an inspection and saves its facts: a value that began, a saved value found again as continued, and nothing for a fact no newer than the saved one. It returns the inspection, with a failure naming each fact it could not save. `main.rs` joins an inspector to it in one line, `|| local.save(inspector.inspect())`, and a function that returns an inspection is itself an `<EnvironmentInspector>`. |
| `CompositeEnvironmentInspector` | many inspectors | Asks each and returns every fact. One that fails does not hide the others. |
| `ScopedEnvironmentInspector` | an inspector, a scope | Keeps the facts, and the failures that name a fact, whose subject is in its scope. |
| `FallbackEnvironmentInspector` | two inspectors | Asks the first. When it reports failures, asks the second and adds its fact for each fact a failure names. The failures stay, so a reader can tell a remembered fact from one just read. |

The last four hold other inspectors, so `main.rs` decides when each source is used by how it nests them. A source is asked first and the saved copy is only the fallback.

The core reads the time only through the function it is handed, `SystemTime::now` in `main.rs`, and reaches the machine only through `<CommandRunner>` and `<FileReader>`.

## Failures

A failure's kind says what a caller can do about it; its message says what happened, and is all the error line on stderr shows. In JSON the kind is the failure's `kind`.

| Kind | Produced when |
| --- | --- |
| `unavailable` | The source could not be asked: a program that is not installed, a file or folder that is missing or cannot be opened, no state folder. |
| `refused` | The source was asked and answered with an error: a command that exits with an error, such as git outside a repository. |
| `unreadable` | The source answered and pwe could not understand the answer: a command's output, a journal line, an unknown journal version, event or outcome, a `report_failed` line, a saved fact pwe cannot decode. |
| `lost` | Facts a source holds are missing from what pwe read: a session's running numbers skip, so its journal is missing events, or GitHub has more pull requests than one answer holds. |
| `unsaved` | A fact was found but could not be saved. It is still returned. |

## Machine facts

Each is one fact mapper over one command, about `Subject::Machine`, read each time it is asked for and saved like every other fact, so its history is kept. A number is in bytes unless its name says otherwise.

| Key | Command | Pieces |
| --- | --- | --- |
| `machine.memory` | `memory_pressure` | `total_bytes`, `used_bytes` (active, wired and compressed together), `active_bytes`, `wired_bytes`, `compressed_bytes`, `free_percent` (the system's own figure) |
| `machine.swap` | `sysctl -n vm.swapusage` | `total_bytes`, `used_bytes` |
| `machine.load` | `sysctl -n vm.loadavg hw.logicalcpu` | `one_minute`, `five_minutes`, `fifteen_minutes` (load averages, not bytes), `cores` |
| `machine.storage` | `df -k /System/Volumes/Data` | `total_bytes`, `available_bytes`, `used_bytes` (all that is not available, whichever volume holds it) |

The commands are macOS's. On another system each is reported as a failure that names its fact.

## Pull request facts

`GitHubPullRequestEnvironmentFactMapper` asks GitHub with one `gh api graphql` call, through the `gh` program the owner has signed in, so pwe holds no token and makes no request of its own. It asks for my open pull requests (`is:pr is:open author:@me archived:false`) and the open pull requests where my review is requested (`review-requested:@me`, which counts a request to a team I am on), up to 100 of each, and how many each search found. When a search found more than the answer holds, the pull requests read are still facts, beside a `lost` failure saying how many were left out. Each pull request is a subject of its own, `Subject::PullRequest`, and each fact is what GitHub said, its word in lower case:

| Key | Value |
| --- | --- |
| `pull_request.state` | GitHub's `state`: `open` |
| `pull_request.draft` | `true` or `false` |
| `pull_request.review_decision` | `approved`, `changes_requested` or `review_required`; absent when GitHub gives none |
| `pull_request.merge_state` | GitHub's `mergeStateStatus`, such as `clean`, `blocked`, `behind`, `dirty`, `unstable` or `unknown` |
| `pull_request.checks` | the rolled-up state of the head commit's checks: `success`, `failure`, `pending`, `error` or `expected`; absent when it has none |
| `pull_request.review_requested` | `true` where my review is requested, `false` on my own |
| `pull_request.title`, `pull_request.url` | as GitHub gives them |

`gh` that is not installed is `unavailable`. `gh` that exits with an error, such as when it is not signed in, is rate limited or is offline, is `refused`, and so is an answer that carries `errors`, even beside data, none of which is read. An answer pwe cannot understand is `unreadable`. Each names no one fact.

One answer takes several seconds, so only the service asks, in a job of its own that waits 15 seconds between answers. `pwe env list` lists what the service saved and never waits on the network; GitHub's failures are in the service's log.

GitHub lists only what is open now: a pull request that closes, merges or no longer waits on my review just stops being listed. Each time GitHub lists a pull request again, its saved facts are observed again, and `pwe env list` shows a pull request's facts only while they were observed within `FactCachePolicy::FIVE_MINUTES`. A pull request GitHub stopped listing leaves the listing within five minutes, with the time it was last seen until then, and every pull request leaves it when the service is stopped or GitHub cannot be asked: the listing shows none rather than a state that may no longer hold. A reader that keeps the listing must treat a pull request fact observed more than five minutes ago as gone. `pwe env history` keeps every value.

## The program

- **Machine**: `ProcessCommandRunner` and `LocalFileReader` implement the core's machine traits; `IntervalInspectionTrigger`, `FileChangeInspectionTrigger` and `StderrInspectionFailureLog` implement the service package's. `FileChangeInspectionTrigger` is the only file that uses `notify`. They hold no rules.
- **Store**: `SQLiteFactStore` implements `<FactStore>` and `<FactHistory>` over one table, in `environment.sqlite` in the state folder. It opens the file the first time it is asked, so a command that reads no facts makes no file. It holds no rules: what counts as a change is decided by `LocalEnvironmentInspector`, inside the store's write transaction.
- **Command line**: `EnvCommand` implements `<Command>`. It holds one `<EnvironmentInspector>` for `pwe env list` and one `<FactHistory>` for `pwe env history`, which prints every value each fact has held, oldest first. JSON is printed only when asked for with `--output json`; the listing for a person is not built, so `pwe env list` or `pwe env history` alone is a usage failure that names the flag.
- **Agents**: the facts are the one source of agent state. `pwe agent list` reads the newest saved facts through `<FactStore>`, and `session_listing()`, a plain function in the program, turns each live session into the agent core's `Agent`: its harness, folder, `agent.state` and since when, its session, a subagent's name and parent, what a blocked agent waits for and an agent's error. A session last heard from longer ago than the `FactCachePolicy` allows is listed with no state, since it was last heard from, because a harness that is killed never reports `ended`. `docs/architecture.md` holds the rules.
- **`main.rs`**: builds the real types and hands them to each other.
- **The service**: `pwe service run` runs two jobs, each on a thread of its own with its own `SQLiteFactStore` on the same file, so a slow source never holds up a fast one. One saves what the harnesses report as soon as a journal changes: `FileChangeInspectionTrigger` watches the journal folder and every journal in it, and also wakes after a second with no change, so a change the system never reported is saved a second late at worst. The other saves what GitHub says, pausing `IntervalInspectionTrigger::EVERY_FIFTEEN_SECONDS`, so it asks every 15 seconds plus the time an answer takes. Each job runs an `EnvironmentMonitor`, in the service package, with its own tests: it inspects an inspector whose facts `LocalEnvironmentInspector` saves, records the failures when they differ from the round before, and waits on its `InspectionTrigger`. `ServiceCommand` holds each job as a function that builds its own inspectors and runs it, since the inspectors cannot be shared between threads, and returns when every job has stopped. `pwe service get launch-agent` prints the launch agent that keeps it going.
- **State**: saved facts and journals live in pwe's state folder: `$XDG_STATE_HOME/pwe` when that is an absolute path, otherwise `~/.local/state/pwe`, otherwise none. The rule lives in one place on each side, `state_folder()` in the program and `stateFolder()` in the extension, and both are tested against `contract/state-folder.json`. With no state folder, the store and the journals each report a failure, and the extension cannot write a journal, so omp shows that error once.

Adding a fact is one new fact mapper file in the fact mappers package and its lines in `main.rs`.

## Rex's session-start text

Rex has text it wants each agent that runs in one of its panes to read at the start of a session: that it runs in Rex, which pane it is in, and how to use `rex`. `pwe rex session-start --agent <harness>` prints that text and exits 0. `RexSessionStart`, in the program, holds every rule and reaches the machine only through `<CommandRunner>`:

- pwe is inside Rex when `REX_BLOCK` is set and not empty. Outside Rex it prints nothing, runs nothing and exits 0, because Rex has nothing to say.
- It reads the Rex app's "Let agents name sessions" setting with `defaults read com.superlogical.rex rex.agents.names-sessions`. `1` asks Rex with `--feature-session-naming=true` and `0` with `--feature-session-naming=false`. A setting that cannot be read, or reads as anything else, leaves the flag out, so Rex uses its own default instead of pwe inventing one.
- It runs `rex __internal session-start --agent <harness>`, from `REX_BIN_DIR` when that is set and from the `PATH` otherwise. A `REX_BIN_DIR` that is not text is `unavailable`.
- Rex that fails is reported with its own failure; Rex that prints only blanks is `unreadable`. Either is one error line on stderr and exit 1.

`main.rs` hands `RexCommand` a function that asks `RexSessionStart`, so its tests hand it a made-up one.

## What a harness reports

An agent program is the only thing that knows what its agents are doing, so it says so itself, as it happens.

1. A small piece of pwe runs inside the harness: an extension for omp, hooks for Claude Code and Codex.
2. On each event, such as a turn starting or a tool call ending, it appends one line of JSON to a journal file. Each session has its own journal. Each line carries the format's version, a running number, the time, the harness, the session and the harness's own name for the event. The time never repeats within a journal, so two events are never taken for one.
3. `JournalEnvironmentClient` reads the new lines. `HarnessEventEnvironmentFactMapper` maps each line, on its own, to the facts it establishes, each with the time the harness observed it, about the session of the harness the line names. Its file reads the line's envelope: the version, the harness, the session, the time and the running number. It remembers the last number of each session from one read to the next, so a gap is reported on the read where it happens. A line it cannot read, a line without a harness, an event or a version it does not know and a gap in the running numbers are each reported. A `report_failed` line, written when the harness could not report one of its events, is reported as a failure naming that event and the error.

   Its session events file reads `session.state` (`live` at the start, `ended` at shutdown), `agent.state`, `agent.folder`, `agent.name`, `agent.parent` and `agent.tool_call` (the call, its tool, its command and whether it is running, finished or failed). `agent.state` is `idle` at the start and `working` while the agent runs. A `user_wait_start` line, written when the agent starts waiting on the user, makes it `blocked`, and `agent.wait` says what for: the `reason`, which is the `approval` of a tool call, the answer to a `question` or a `plan_review`, and, where there is one, the `call` and its `tool`. When the wait began is that fact's `since`. A `user_wait_end` line with the same reason and call ends the wait. An `agent_end` line carries how the run ended as its `outcome`: `done`, `error` with the harness's `error` text, which becomes `agent.error`, or `aborted`, which leaves the agent `idle`. `agent.error` is the error of the newest run that ended in one, so it says why only while `agent.state` is `error`. An end with no outcome, or one pwe does not know, is reported.

   Waits can overlap, such as two tool calls awaiting approval at once. The agent is `working` again only when its last open wait ends. When the wait `agent.wait` shows ends while another is still open, `agent.wait` shows the open one from then on. The end of a run closes every wait. Each session's open waits are remembered by the fact mapper beside its running numbers, in `OpenWaits`, so mapping one line stays a function of that line alone, and a hook that writes one line per event needs no memory of its own.

   Its usage events file reads a `usage` event, what the harness knows of an account's limits. It becomes facts about `Subject::Account`: `quota.plan`, and for each window `quota.<window>` or `quota.<window>.<tier>` with `used_percent` and, where known, `duration_ms` and `resets_at_ms`. When the session uses that account, it also becomes the session's `agent.account`. The harness asks the provider with its own sign-in, so pwe holds no credential and makes no request.

   `HarnessEventEnvironmentFactMapper::reports()` says which subjects the harnesses report, sessions and accounts, and `main.rs` hands it to the `ScopedEnvironmentInspector` that lists their saved facts.
4. `LocalEnvironmentInspector` saves them.

The newest saved fact for a key is what is true now. The earlier ones are the history.

When the service starts it reads every journal from the top. A fact already saved is no newer than the saved one, so `LocalEnvironmentInspector` saves nothing for it. Nothing is saved twice, and nothing is lost while the service was not running. A missing running number means the harness lost an event, and pwe reports it.

Adding an agent program is one fact mapper file and that program's hooks.

## The omp extension

The extension shows pwe's facts inside omp and reports omp's events to pwe. It is written in TypeScript and holds no rules.

- **Showing**: its own `<EnvironmentInspector>` has one implementation, `PweEnvironmentInspector`, which runs `pwe env list --output json` through `<CommandRunner>` (`OmpCommandRunner`) and has a plain function decode the JSON. It decodes what pwe printed even when pwe exits 1, and never throws. A subject of a type it does not know is kept whole and shown as unknown, so two of them are never taken for one. A failure without a kind, or of a kind it does not know, is decoded as `unknown`. Its own failures have kinds too: pwe that cannot be run is `unavailable`, pwe that exits with a usage failure is `refused`, and an answer it cannot read is `unreadable`. A second plain function turns an inspection into lines of text, and `/pwe-env` prints them, each failure by its message. That is all the display there is until the real one is designed.
- **Reporting**: `OmpEventObserver` listens for eleven of omp's events, has a plain function turn each payload into the `HarnessEvent`s it means, and hands each to `<HarnessEventReporter>`. `JournalHarnessEventReporter` numbers it, gives it a time that never repeats, and appends it to that session's journal through `<FileAppender>`. A switch to another session starts that session's journal. When turning or appending an event throws, `OmpFailureReporter` reports a `report_failed` event naming the event and the error; when that cannot be written either, omp shows the error once. The harness is never broken.
- **Waits and ends**: a tool call awaiting approval (`tool_approval_requested` to `tool_approval_resolved`), a call of omp's `ask` tool (`tool_execution_start` to `tool_execution_end`, beside the tool call itself) and a plan review (`plan_review_requested` to `plan_review_resolved`) each start and end a wait. omp's `agent_end` carries no reason, so the extension reads the last answer among its messages, as omp's own Warp bridge does: a `stopReason` of `error` is the outcome `error` with omp's `errorMessage`, `aborted` is `aborted`, and anything else is `done`. An `agent_end` that omp will continue (`willContinue`) is not an end and is not reported. A payload without a field its line needs, such as messages or an error's message, becomes a `report_failed` line. Unlike the Warp bridge, every abort is `aborted`, because omp's test of whether an abort came from the user is not part of its extension interface.
- **Subagents**: omp gives each subagent session its own extension runner with that session's own session manager, so every event reaches the extension with the session it happened in and a subagent's lines go to its own journal, never to its parent's. omp runs a task subagent without a UI and without asking for approvals, so its `ask` tool is absent and a policy that still asks is denied at once.
- **Usage**: on a session's start and each time an agent stops, `OmpUsageObserver` asks `<UsageReporter>` to report usage for the main agent. `IntervalUsageReporter` reads at most once a minute: it asks `<UsageReader>` what omp knows of each account's limits and reports one `usage` event per account. `OmpUsageReader` is the only file that touches omp's sign-ins; it makes no request of its own. An account omp gives no email for is named by omp's credential id, such as `credential 3`; an account with neither is a `report_failed` event. A window whose length omp does not know has no `duration_ms`. A limit without a window or a used share is left out.
- **Rex's session-start text**: on `before_agent_start` for the main agent, `OmpRexSessionStartObserver` asks `<RexSessionStart>` for the text and adds it after omp's system prompt, which omp hands over afresh each time, so the text is added once per request. A subagent is left alone and nothing is asked. `PweRexSessionStart` runs `pwe rex session-start --agent omp` through `<CommandRunner>`: what it prints is the text, an exit other than 0 is a failure with pwe's error line, and pwe that cannot be run is a failure too. No text leaves the prompt alone. A failure leaves it alone and warns once per omp process. pwe remembers nothing between runs, so `CachedRexSessionStart` keeps the first answer for the rest of the omp process and asks again after a failure no sooner than a minute later, by `<Clock>`. `/rex-session-start` shows the text, or that nothing was sent and why.
- **Installing**: the extension is an omp plugin. `omp plugin link extensions/omp` loads it from a checkout.
- **`index.ts`**: builds the real types and hands them to each other.

## The whole path

`just e2e` runs one real omp session, with the extension and the service, against a scratch state folder, and checks that `pwe env list` and `pwe env history` then show the session, its states and its tool call. It needs omp signed in and takes about twenty seconds, so it is run by hand before a pull request and after an omp upgrade, and never in CI.

## What pwe and a tool share

pwe and a tool share two formats and one rule, and nothing else: the fact, as JSON, the journal line, and where the state folder is. Each format carries a version number. `contract/` holds saved examples of all three. The Rust tests and the TypeScript tests read the same examples, so neither side can change a format or the rule alone.

## Rejected

| Idea | Why |
| --- | --- |
| pwe asking an AI provider for usage itself | It would have to read the harness's saved sign-in and call the provider as the harness. The harness already does both, so it reports what it learns. The cost: usage is only as fresh as the last harness session. |
| Working out afterwards which agent made a git change, from git's logs and the harness's session files | It guesses. Over 15 days it named the wrong session for 287 of 2,169 changes it called certain. |
| A confidence label on each fact | A fact reported by the thing that acted needs none. |
| Reading a harness's session files | They are written for the harness, change without notice, and are read after the fact. |
| A separate model for sessions | An agent's activity is a fact about the environment. |
| The same rules written again in the extension | Two copies drift apart. |
| A second store for history | Two copies drift apart. The store that never overwrites is the history. |
| Saving the journal position | A crash between reading and saving would lose events. Reading again is safe because a repeat is no newer than what is saved. |
| Asking GitHub for my recently closed and merged pull requests, so a closed one's state changes | A pull request closed while the service was stopped, beyond the most recent ones asked for, or one whose review I gave, would stay `open` forever. |
| Asking GitHub from `pwe env list` | One answer takes several seconds. The service asks, and the listing reads what it saved. |

## Not built yet

Each line is one pull request, in this order. Delete a line when it is built.


## Undecided

- A session resumed in a new omp process numbers its lines from 1 again in the same journal.
- A subagent's name is omp's registry id, such as `0-Explore`, and its parent is read from the parent's session file name.
- How long to keep journals and history. 100,020 events became 100,040 saved facts in a 28 MB file.
- A session whose harness was killed stays live in the saved facts, so `pwe agent list` shows it as unknown until its history is no longer kept.
