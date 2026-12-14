import { describe, expect, test } from "bun:test";
import { OmpEventObserver } from "../../../src/omp-event-observer.ts";
import { OmpFailureReporter } from "../../../src/omp-failure-reporter.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { OmpEventsSpy } from "../../helpers/omp-events-spy.ts";
import { UsageReaderStub } from "../../helpers/usage-reader-stub.ts";
import { IntervalUsageReporter } from "../../../src/interval-usage-reporter.ts";

function makeSUT() {
  const omp = new OmpEventsSpy();
  const reporter = new HarnessEventReporterSpy();
  const reader = new UsageReaderStub();
  reader.report = { accounts: [] };
  new OmpEventObserver(
    reporter,
    new OmpFailureReporter(reporter),
    new IntervalUsageReporter(reporter, new ClockStub()),
    () => reader,
  ).observe(omp);
  return { omp, reporter, reader };
}

function settled(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("OmpEventObserver", () => {
  test("subscribes to the six journal events and session_switch", () => {
    const { omp } = makeSUT();

    expect([...omp.handlers.keys()].sort()).toEqual([
      "agent_end",
      "agent_start",
      "session_shutdown",
      "session_start",
      "session_switch",
      "tool_execution_end",
      "tool_execution_start",
    ]);
  });

  test("reports each event mapped with the session it happened in", () => {
    const { omp, reporter } = makeSUT();
    omp.sessionId = "01b7";
    omp.agent = { kind: "sub", id: "EnvFixes", name: "task", depth: 1 };
    omp.parentSession = "/sessions/-work/2026-12-14T01-03-22-562Z_01a2.jsonl";

    omp.emit("session_start");
    omp.emit("tool_execution_start", { toolCallId: "toolu_1", toolName: "bash", args: { command: "git status" } });

    expect(reporter.reported).toEqual([
      { session: "01b7", event: "session_start", folder: "/work", agent: "EnvFixes", parent: "01a2" },
      { session: "01b7", event: "tool_execution_start", call: "toolu_1", tool: "bash", command: "git status" },
    ]);
  });

  test("reports a session switch as the start of the new session", () => {
    const { omp, reporter } = makeSUT();
    omp.sessionId = "01c3";

    omp.emit("session_switch", { reason: "fork", previousSessionFile: "/sessions/x_01a2.jsonl" });

    expect(reporter.reported).toEqual([{ session: "01c3", event: "session_start", folder: "/work" }]);
  });

  test("never throws from a handler", () => {
    const { omp, reporter } = makeSUT();
    reporter.report = () => {
      throw new Error("reporter broke");
    };

    expect(() => omp.emit("agent_start")).not.toThrow();
  });

  test("reports an event it could not report as a failed report naming the event and the error", () => {
    const { omp, reporter } = makeSUT();
    const report = reporter.report.bind(reporter);
    reporter.report = (event) => {
      if (event.event === "agent_start") throw new Error("disk full");
      report(event);
    };

    omp.emit("agent_start");

    expect(reporter.reported).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "agent_start", error: "disk full" },
    ]);
  });

  test("tells the user once when it cannot report even the failure", () => {
    const { omp, reporter } = makeSUT();
    reporter.report = () => {
      throw new Error("disk full");
    };

    omp.emit("agent_start");
    omp.emit("agent_end");

    expect(omp.notified).toEqual([{ message: "pwe cannot report omp events: disk full", type: "error" }]);
  });

  test("reports usage after the event that read it", async () => {
    const { omp, reporter, reader } = makeSUT();
    reader.report = { accounts: [{ provider: "anthropic", account: "me@example.com", inUse: true, limits: [] }] };

    omp.emit("agent_end");
    await settled();

    expect(reporter.reported.map((e) => e.event)).toEqual(["agent_end", "usage"]);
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
      { session: "01a2", event: "agent_end" },
      { session: "01a2", event: "report_failed", failed_event: "usage", error: "usage endpoint down" },
    ]);
  });
});
