# Architecture

![The design](architecture.png)

The picture is drawn from `docs/architecture.json`. `<Name>` is a trait. `name()` is a plain function.

The environment engine, which reports facts about the owner's development environment for `pwe env list`, is described in `docs/environment.md`. Its facts are the one source of agent state: `pwe agent list` reads the facts the harnesses reported. The picture does not show the environment engine yet, and still shows the harnesses and status sources the agent core no longer has.

## Packages

| Package | Path | May use |
| --- | --- | --- |
| program | repo root | the cores, the environment fact mappers and JSON, the service, `rusqlite`, `notify`; `serde_json` in its tests |
| agent core | `engines/agent` | the standard library |
| environment core | `engines/environment` | the standard library |
| environment fact mappers | `engines/environment-fact-mappers` | the environment core, `serde_json` |
| environment JSON | `engines/environment-json` | the environment core, `serde_json` |
| service | `engines/service` | the environment core |

An engine gets its own package under `engines/`, and so does each part of an engine that needs a library its core must not have. The workspace lists `members = ["engines/*"]` and `default-members = [".", "engines/*"]`, so a plain `cargo test` covers every engine; `cargo test -p pwe` does not. The compiler does not report unused public parts of a core, so delete what the program stops using.

## The core

- `Agent` is one live session of an agent program, as its harness reported it: the harness, the session, and where known its folder, its `State` and when that state began, and for a subagent its name and the session that started it. `Agent::new` makes one from the harness, the session and a time, the only way the compiler allows outside the core; every other fact starts unknown, so a new fact touches no caller.
- `State` is one of the five states a harness reports: `idle`, `working`, `blocked` with what it waits for, `done`, and `error` with the error. `word()` names it. An agent whose state pwe cannot tell has none.
- `list()` takes the agents, the failures and the time, and returns a `Listing` with the agents in order of need. It changes nothing.

The core takes every fact as a value, the current time included, and depends on nothing: the environment packages and the agent core do not use each other.

## The program

- **Agents from facts**: `session_listing()` is a plain function from the newest saved facts, as `<FactStore>` returns them, to a `Listing`. It lists every session whose `session.state` is `live`, so a session that ended, or that has no `session.state`, is left out. Its state is `agent.state` and began at that fact's `since`; a blocked agent carries the `reason` and `tool` of `agent.wait`, and an agent in error carries `agent.error` when that was observed since the error began. A harness reports only on events and never reports the end of a session it did not see end, so when the session was last heard from, its newest fact's `observed`, is longer ago than the `FactCachePolicy` allows, or its state is a word pwe does not know, pwe claims no state: the agent is listed with none, since it was last heard from. `main.rs` hands it one day, the age `pwe env list` also stops showing a saved fact at. Saved facts that cannot be read are the listing's failure.
- **Readers**: `<FileReader>` and `<CommandRunner>`, from the environment core, shared by every environment fact mapper. `LocalFileReader` reads and `ProcessCommandRunner` runs. They hold no rules.
- **Presentation**: a plain function per view, from a `Listing` to what is shown. `agent_view()` prints one row per agent: its state, how long it has been in it, such as `done 2m`, its harness, its folder, its session, and then the subagent's name and the session that started it, what a blocked agent waits for, the error, or for an agent with no state `unknown` and when it was last heard from. `agent_json()` prints the listing as JSON for `--output json`, with a version number; `contract/agent-list.json` holds a saved example. A value that is unknown is left out of the JSON. Text a harness reported is printed with its control characters removed, so it cannot steer the terminal.
- **Command line**: each noun implements `<Command>` (`RexCommand`, `AgentCommand`) and gives its words and its lines of help. `Commands` hands the words to the noun and is not itself a `<Command>`. An answer carries the output, the error text and the exit code. `AgentCommand` holds a function that returns a `Listing`; `main.rs` hands it one that asks `session_listing()` about the saved facts, and its tests hand it a made-up one.
- **Failures**: when the saved facts cannot be read, `pwe agent list` prints one error line and exits 1, in both forms.
- **`main.rs`**: builds the real types and hands them to each other. It is the only file that names them. It hands over raw values, even a missing one, and the code that receives a value decides what to do without it.

Adding an agent program is its hooks and one fact mapper in the environment fact mappers package, described in `docs/environment.md`; `pwe agent list` needs no change.

## Agent states

| State | Meaning |
| --- | --- |
| `idle` | The session started, or its last run was aborted, and nothing runs. |
| `working` | A run is going on and nothing waits on the owner. |
| `blocked` | The agent waits on the owner: an approval, an answer or a plan review. |
| `done` | Its last run finished. |
| `error` | Its last run ended in an error. |

An agent with no state is shown as `unknown`.

1. **Show only what the harness reported.** The state is the newest `agent.state` fact, the same one `pwe env list` shows, so the two never disagree about one agent.
2. **When pwe cannot tell, claim no state.**
3. **List by need:** `blocked`, `error`, `done`, `working`, `idle`, unknown; newest first within a state.

## Rejected

| Idea | Why |
| --- | --- |
| A `just check` search that keeps program names out of the core | The core cannot use the program: it does not depend on it, so the build fails. The word "omp" in a core string harms nothing. |
| The core reading a program's files itself | Its tests would touch disk, and each new program would add its own case to the core. |
| Feeding the agent core from a harness's own session files, a harness and a status source per program, joined by rules | A second model of agent state beside the facts, with nine states, so `pwe agent list` and `pwe env list` could disagree about one agent. The harness reports its state as it happens. |
| Turning `done` into `idle` after 10 minutes | `pwe env list` would still say `done`. |
| A joined harness that is itself a `<Harness>` | `list()` walks a plain list. |
| One reader trait per harness | It puts each program's paths and commands in code no test reaches. |
| A view trait, view model or presenter type | One view exists. Add the trait when one running program feeds two live views. |
| A rule that depends on a setting the owner can change | He may change it. |
| A core without the standard library | The owner kept the full standard library. |
| pwe starting agents (`omp --mode rpc`, `omp acp`) or `omp stream` | pwe only reads. `omp stream` broadcasts the screen publicly. |
| Comparing the real module graph with the design in `just check` | A script policing the design. Packages are the compiler-checked boundary. |
| The name "may need you" for `busy` | Indirect. `busy` is the agent programs' own word. |
| A timing rule for whether a pending omp edit awaits approval | A guess; the edit is `busy`. |

## Not built yet

Each line is one pull request, in this order. Delete a line when it is built.

4. A Rex fact mapper: what Rex reports of each agent's pane, as facts.
5. Claude Code's hooks and their fact mapper.
6. Codex's hooks and their fact mapper, after its hooks are tested with its background server on. It gives each window's process id, since Rex can join a Codex window by nothing else.
7. omp's relay, as a fact mapper: `omp collab list` says when an agent needs input. It needs a relay program kept running; retest on the current omp first.
