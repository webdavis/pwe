import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { toHarnessEvents, type OmpPayload, type OmpSession } from "../../../src/harness-event-mapping.ts";
import { JournalHarnessEventReporter } from "../../../src/journal-harness-event-reporter.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { FileAppenderSpy } from "../../helpers/file-appender-spy.ts";

const contract = readFileSync(new URL("../../../../../contract/omp-events.jsonl", import.meta.url), "utf8")
  .trimEnd()
  .split("\n")
  .map((line) => JSON.parse(line) as Record<string, unknown>);

const main: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };
const subagent: OmpSession = {
  id: "01b7",
  folder: "/work",
  agent: { kind: "sub", id: "EnvFixes" },
  parentSessionFile: "/sessions/-work/2026-12-14T01-03-22-562Z_01a2.jsonl",
};

const examples: [number, string, OmpPayload, OmpSession][] = [
  [1765670400000, "session_start", {}, main],
  [1765670401000, "agent_start", {}, main],
  [
    1765670402000,
    "tool_execution_start",
    { toolCallId: "toolu_1", toolName: "bash", args: { command: 'git commit -m "first"' } },
    main,
  ],
  [1765670402500, "session_start", {}, subagent],
  [1765670403000, "tool_execution_end", { toolCallId: "toolu_1", toolName: "bash", isError: false }, main],
  [
    1765670404000,
    "agent_end",
    { messages: [{ role: "assistant", content: [{ type: "text", text: "Committed." }], stopReason: "stop" }] },
    main,
  ],
  [1765670405000, "session_shutdown", {}, main],
  [1765670406000, "tool_execution_start", { toolName: "read" }, subagent],
];

describe("the pinned omp events contract", () => {
  test("example payloads become exactly the contract's lines", () => {
    const appender = new FileAppenderSpy();
    const clock = new ClockStub();
    const reporter = new JournalHarnessEventReporter(appender, clock, "/state/pwe");

    for (const [time, name, payload, session] of examples) {
      clock.time = time;
      for (const event of toHarnessEvents(name, payload, session)) reporter.report(event);
    }

    const lines = appender.appended.map((a) => JSON.parse(a.text) as Record<string, unknown>);
    expect(lines.map(Object.keys)).toEqual(contract.map(Object.keys));
    expect(lines).toEqual(contract);
  });
});
