import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { JournalHarnessEventReporter } from "../../../src/journal-harness-event-reporter.ts";
import { toUsageEvents } from "../../../src/usage-event-mapping.ts";
import type { UsageReport } from "../../../src/usage-report.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { FileAppenderSpy } from "../../helpers/file-appender-spy.ts";

const contract = readFileSync(new URL("../../../../../contract/omp-usage-events.jsonl", import.meta.url), "utf8")
  .trimEnd()
  .split("\n")
  .map((line) => JSON.parse(line) as Record<string, unknown>);

const example: UsageReport = {
  accounts: [
    {
      provider: "anthropic",
      account: "me@example.com",
      plan: "Max 20x",
      inUse: true,
      limits: [
        { window: { id: "5h", durationMs: 18_000_000, resetsAtMs: 1765677600000 }, usedFraction: 0.42 },
        { window: { id: "7d", durationMs: 604_800_000, resetsAtMs: 1766030400000 }, usedFraction: 0.77 },
        { window: { id: "7d", durationMs: 604_800_000 }, tier: "fable", usedFraction: 0.055 },
      ],
    },
    {
      provider: "openai-codex",
      account: "me@example.com",
      plan: "pro",
      inUse: false,
      limits: [{ window: { id: "5h", durationMs: 18_000_000, resetsAtMs: 1765674000000 }, usedFraction: 0.31 }],
    },
  ],
};

describe("the pinned omp usage events contract", () => {
  test("an example usage report becomes exactly the contract's lines", () => {
    const appender = new FileAppenderSpy();
    const clock = new ClockStub();
    const reporter = new JournalHarnessEventReporter(appender, clock, "/journal");
    clock.time = 1765670400000;
    for (let earlier = 0; earlier < 6; earlier += 1) reporter.report({ session: "01a2", event: "agent_start" });

    clock.time = 1765670460000;
    for (const event of toUsageEvents(example, "01a2")) reporter.report(event);

    const lines = appender.appended.slice(6).map((a) => JSON.parse(a.text) as Record<string, unknown>);
    expect(lines.map((line) => JSON.stringify(line))).toEqual(contract.map((line) => JSON.stringify(line)));
  });
});
