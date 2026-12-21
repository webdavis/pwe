import { describe, expect, test } from "bun:test";
import { IntervalUsageReporter } from "../../../src/interval-usage-reporter.ts";
import { OmpFailureReporter } from "../../../src/omp-failure-reporter.ts";
import { OmpUsageObserver } from "../../../src/omp-usage-observer.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { OmpEventsSpy } from "../../helpers/omp-events-spy.ts";
import { UsageReaderStub } from "../../helpers/usage-reader-stub.ts";

function makeSUT() {
  const omp = new OmpEventsSpy();
  const reporter = new HarnessEventReporterSpy();
  const reader = new UsageReaderStub();
  reader.report = { accounts: [] };
  new OmpUsageObserver(
    new IntervalUsageReporter(reporter, new ClockStub()),
    new OmpFailureReporter(reporter),
    () => reader,
  ).observe(omp);
  return { omp, reporter, reader };
}

function settled(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("OmpUsageObserver", () => {
  test("subscribes to the start of a session, a session switch and the end of an agent", () => {
    const { omp } = makeSUT();

    expect([...omp.handlers.keys()].sort()).toEqual(["agent_end", "session_start", "session_switch"]);
  });

  test("reports the usage it reads", async () => {
    const { omp, reporter, reader } = makeSUT();
    reader.report = { accounts: [{ provider: "anthropic", account: "me@example.com", inUse: true, limits: [] }] };

    omp.emit("agent_end");
    await settled();

    expect(reporter.reported.map((e) => e.event)).toEqual(["usage"]);
  });

  test("reads usage when a session starts", () => {
    const { omp, reader } = makeSUT();

    omp.emit("session_start");

    expect(reader.reads).toBe(1);
  });

  test("reads usage when an agent ends, and on no other event", () => {
    const { omp, reader } = makeSUT();

    for (const name of ["agent_start", "tool_execution_end", "session_shutdown", "agent_end"]) omp.emit(name);

    expect(reader.reads).toBe(1);
  });

  test("reads no usage for a subagent", () => {
    const { omp, reader } = makeSUT();
    omp.agent = { kind: "sub", id: "EnvFixes", name: "task", depth: 1 };

    omp.emit("session_start");

    expect(reader.reads).toBe(0);
  });

  test("reports a usage read that fails as a failed usage report", async () => {
    const { omp, reporter, reader } = makeSUT();
    reader.read = async () => {
      throw new Error("usage endpoint down");
    };

    omp.emit("agent_end");
    await settled();

    expect(reporter.reported).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "usage", error: "usage endpoint down" },
    ]);
  });
});
