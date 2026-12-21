# Environment

`pwe env list --output json` prints the facts of the owner's development environment as JSON: branches, pull requests, what each agent is running. pwe holds every rule. A tool that shows the facts, such as the omp extension, holds none.

`<Name>` is a trait. `name()` is a method or a plain function.

## Packages

| Package | Path | May use |
| --- | --- | --- |
| program | repo root | the cores, `serde_json`, `rusqlite` |
| environment core | `engines/environment` | the standard library, `serde_json` |
| omp extension | `extensions/omp` | omp's extension interface |

The environment core and the agent core do not use each other.

## The core

- `EnvironmentFact` is one thing that is true about the environment: its identity, its value, and when it was observed.
- `FactValue` is text, a number, or named pieces that are each a value, such as the bytes of memory used and in all. pwe reports the plain numbers; how to show them is the choice of whatever shows them.
- `FactIdentity` says which fact it is: the subject it is about, and its key. A `Subject` is a folder, this machine, one session of a harness, or an account with an AI provider. A subagent is a session of its own, with facts that name it and the session that started it. In JSON a subject names its `type` and then the parts that type has, so a reader that meets a type it does not know can tell that it does not know it.
- `<EnvironmentInspector>` answers with facts. `inspect()` is its only method and returns an `Inspection`: the facts, and each failure that kept a fact from being read. A failure carries the identity of the fact it could not read, so a reader can show that fact as unknown instead of showing nothing. A failure that is about no one fact, such as saved facts that could not be read, carries only its message. Everything that wants facts asks one, and never learns where they came from.
- `<EnvironmentClient>` reaches one outside source. `fetch()` returns that source's raw answer; what to ask is fixed when the client is built.
- `<EnvironmentFactMapper>` is one question, such as the current git branch, in one file: what to ask, `names()`, the one fact it answers with if there is one, and `map()`, from the raw answer to an `Inspection`. Nothing else learns the shape of a tool's output.
- `CommandEnvironmentClient` runs one command through `<CommandRunner>`. `JournalEnvironmentClient` reads every journal in a folder through `<FileReader>` and returns the whole lines it has not returned before. A line still being written waits for the next fetch. When one journal cannot be read, the fetch fails and names it, and no line of the others is passed over.
- `encode()` is a plain function from an `Inspection` to JSON, and `encode_history()` from saved facts to JSON. `encode_value()` and `decode_value()` write and read one value, which is how the store keeps it.
- `SavedFact` is a value a fact held: its identity, the value, since when, and when it was last observed.
- `<FactStore>` keeps saved facts. `retrieve()` returns the newest for each identity. `insert()` takes changes: a value that began, or a saved value observed again. `<FactHistory>` returns the saved facts since a given time.
- `FactCachePolicy` says whether a saved fact is still fresh enough to show: it holds the greatest age allowed, counted from when the fact was last observed. `main.rs` sets one day.

Six inspectors implement `<EnvironmentInspector>`:

| Inspector | Built from | What `inspect()` does |
| --- | --- | --- |
| `ExternalEnvironmentInspector` | a client, a fact mapper, a clock | Fetches, then has the fact mapper map the answer. A fetch that fails is reported with the fact the fact mapper names. |
| `LocalEnvironmentInspector` | a store, a policy, a clock | Returns the saved facts the policy allows, each observed when it was last seen. |
| `CompositeEnvironmentInspector` | many inspectors | Asks each and returns every fact. One that fails does not hide the others. |
| `SavingEnvironmentInspector` | an inspector, a store | Asks the inspector. Saves a value that began, continues a saved value found again, and saves nothing for a fact no newer than the saved one. A fact it could not save is still returned, beside a failure that names it. |
| `ScopedEnvironmentInspector` | an inspector, a scope | Keeps the facts, and the failures that name a fact, whose subject is in its scope. |
| `FallbackEnvironmentInspector` | two inspectors | Asks the first. When it reports failures, asks the second and adds its fact for each fact a failure names. The failures stay, so a reader can tell a remembered fact from one just read. |

The last four hold other inspectors, so `main.rs` decides when each source is used by how it nests them. A source is asked first and the saved copy is only the fallback.

The core reads the time only through `<Clock>`, and reaches the machine only through `<CommandRunner>` and `<FileReader>`.

## Machine facts

Each is one fact mapper over one command, about `Subject::Machine`, read each time it is asked for and never saved: it changes with every reading, so its history would be all noise. A number is in bytes unless its name says otherwise.

| Key | Command | Pieces |
| --- | --- | --- |
| `machine.memory` | `memory_pressure` | `total_bytes`, `used_bytes` (active, wired and compressed together), `active_bytes`, `wired_bytes`, `compressed_bytes`, `free_percent` (the system's own figure) |
| `machine.swap` | `sysctl -n vm.swapusage` | `total_bytes`, `used_bytes` |
| `machine.load` | `sysctl -n vm.loadavg hw.logicalcpu` | `one_minute`, `five_minutes`, `fifteen_minutes` (load averages, not bytes), `cores` |
| `machine.storage` | `df -k /System/Volumes/Data` | `total_bytes`, `available_bytes`, `used_bytes` (all that is not available, whichever volume holds it) |

The commands are macOS's. On another system each is reported as a failure that names its fact.

## The program

- **Machine**: `ProcessCommandRunner`, `LocalFileReader`, `SystemClock`, `IntervalPause` and `StderrWatchLog` implement the core's machine traits. They hold no rules.
- **Store**: `SQLiteFactStore` implements `<FactStore>` and `<FactHistory>` over one table, in `~/.local/state/pwe/environment.sqlite`. It opens the file the first time it is asked, so a command that reads no facts makes no file. It holds no rules: what counts as a change is decided by `SavingEnvironmentInspector`.
- **Command line**: `EnvCommand` implements `<Command>`. It holds one `<EnvironmentInspector>` for `pwe env list` and one `<FactHistory>` for `pwe env history`, which prints every value each fact has held, oldest first. JSON is printed only when asked for with `--output json`; the listing for a person is not built, so `pwe env list` or `pwe env history` alone is a usage failure that names the flag.
- **`main.rs`**: builds the real types and hands them to each other.
- **The service**: `pwe service run` asks a `SavingEnvironmentInspector` again and again, once a second, so what the harnesses report is saved while no one is asking. Its loop is `EnvironmentWatch`, in the core, with its own tests: it inspects, records the failures when they differ from the round before, and pauses. `pwe service get launch-agent` prints the launch agent that keeps it going.
- **State**: saved facts and journals live under `$XDG_STATE_HOME/pwe`, or `~/.local/state/pwe`.

Adding a fact is one new fact mapper file and its lines in `main.rs`.

## What a harness reports

An agent program is the only thing that knows what its agents are doing, so it says so itself, as it happens.

1. A small piece of pwe runs inside the harness: an extension for omp, hooks for Claude Code and Codex.
2. On each event, such as a turn starting or a tool call ending, it appends one line of JSON to a journal file. Each session has its own journal. Each line carries the format's version, a running number, the time, the harness, the session and the harness's own name for the event. The time never repeats within a journal, so two events are never taken for one.
3. `JournalEnvironmentClient` reads the new lines. The harness's fact mapper maps each line, on its own, to the facts it establishes, each with the time the harness observed it. `OmpEventFactMapper` reads `agent.state` (`idle`, `working`, `ended`), `agent.folder`, `agent.name`, `agent.parent` and `agent.tool_call` (the call, its tool, its command and whether it is running, finished or failed). A line it cannot read, an event it does not know and a gap in the running numbers are each reported.

   A `usage` event is what the harness knows of an account's limits. It becomes facts about `Subject::Account`: `quota.plan`, and for each window `quota.<window>` or `quota.<window>.<tier>` with `used_percent`, `duration_ms` and, where known, `resets_at_ms`. When the session uses that account, it also becomes the session's `agent.account`. The harness asks the provider with its own sign-in, so pwe holds no credential and makes no request.
4. `SavingEnvironmentInspector` saves them.

The newest saved fact for a key is what is true now. The earlier ones are the history.

When the service starts it reads every journal from the top. A fact already saved is no newer than the saved one, so `SavingEnvironmentInspector` saves nothing for it. Nothing is saved twice, and nothing is lost while the service was not running. A missing running number means the harness lost an event, and pwe reports it.

Adding an agent program is one fact mapper file and that program's hooks.

## The omp extension

The extension shows pwe's facts inside omp and reports omp's events to pwe. It is written in TypeScript and holds no rules.

- **Showing**: its own `<EnvironmentInspector>` has one implementation, `PweEnvironmentInspector`, which runs `pwe env list --output json` through `<CommandRunner>` (`OmpCommandRunner`) and has a plain function decode the JSON. It decodes what pwe printed even when pwe exits 1, and never throws. A subject of a type it does not know is kept whole and shown as unknown, so two of them are never taken for one. A second plain function turns an inspection into lines of text, and `/pwe-env` prints them. That is all the display there is until the real one is designed.
- **Reporting**: `OmpEventObserver` is the only file that touches omp. It listens for seven of omp's events, has a plain function turn each payload into a `HarnessEvent`, and hands it to `<HarnessEventReporter>`. `JournalHarnessEventReporter` numbers it, gives it a time that never repeats, and appends it to that session's journal through `<FileAppender>`. A switch to another session starts that session's journal. An append that fails is swallowed, so the harness is never broken; pwe sees the gap in the numbers.
- **Usage**: on a session's start and each time an agent stops, for the main agent and at most once a minute, `UsageReporting` asks `<UsageReader>` what omp knows of each account's limits and reports one `usage` event per account. `OmpUsageReader` is the only file that touches omp's sign-ins; it makes no request of its own. An account omp gives no email for is left out.
- **Installing**: the extension is an omp plugin. `omp plugin link extensions/omp` loads it from a checkout.
- **`index.ts`**: builds the real types and hands them to each other.

## The whole path

`just e2e` runs one real omp session, with the extension and the service, against a scratch state folder, and checks that `pwe env list` and `pwe env history` then show the session, its states and its tool call. It needs omp signed in and takes about twenty seconds, so it is run by hand before a pull request and after an omp upgrade, and never in CI.

## The two formats

pwe and a tool share two formats, and nothing else: the fact, as JSON, and the journal line. Each carries a version number. `contract/` holds saved examples of both. The Rust tests and the TypeScript tests read the same examples, so neither side can change a format alone.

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

## Not built yet

Each line is one pull request, in this order. Delete a line when it is built.


## Undecided

- A session resumed in a new omp process numbers its lines from 1 again in the same journal.
- A subagent's name is omp's registry id, such as `0-Explore`, and its parent is read from the parent's session file name.
- How long to keep journals and history. 100,020 events became 100,040 saved facts in a 28 MB file.
- A gap in a session's running numbers is noticed only among the lines read together. A gap that falls between two reads is noticed when the journals are next read from the top.
- omp's events for an agent that is blocked on an approval or a question are not mapped yet.
- An agent's state from its harness is an environment fact (`agent.state`). Whether the agent core's `pwe agent list` should also be fed from it through `<StatusSource>` is open.
- `docs/architecture.md` names the shared readers `<Disk>` and `<Programs>`. This plan names them `<FileReader>` and `<CommandRunner>`. One pair of names should remain.
