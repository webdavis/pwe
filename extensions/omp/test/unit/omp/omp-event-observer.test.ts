import { describe, expect, test } from "bun:test";
import type { CommandOutcome } from "../../../src/command-runner.ts";
import { OmpEventObserver } from "../../../src/omp-event-observer.ts";
import { OmpFailureReporter } from "../../../src/omp-failure-reporter.ts";
import { CommandRunnerSpy } from "../../helpers/command-runner-spy.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { OmpEventsSpy } from "../../helpers/omp-events-spy.ts";

function makeSUT() {
  const omp = new OmpEventsSpy();
  const reporter = new HarnessEventReporterSpy();
  const runner = new CommandRunnerSpy();
  runner.outcome = { stdout: "Fri Dec 18 07:30:51 2026  \n", stderr: "", code: 0 };
  new OmpEventObserver(reporter, new OmpFailureReporter(reporter), 4242, runner).observe(omp);
  return { omp, reporter, runner };
}

describe("OmpEventObserver", () => {
  test("subscribes to the events it journals and session_switch", () => {
    const { omp } = makeSUT();

    expect([...omp.handlers.keys()].sort()).toEqual([
      "agent_end",
      "agent_start",
      "plan_review_requested",
      "plan_review_resolved",
      "session_shutdown",
      "session_start",
      "session_switch",
      "tool_approval_requested",
      "tool_approval_resolved",
      "tool_execution_end",
      "tool_execution_start",
    ]);
  });

  test("reports each event mapped with the session it happened in", async () => {
    const { omp, reporter } = makeSUT();
    omp.sessionId = "01b7";
    omp.agent = { kind: "sub", id: "EnvFixes", name: "task", depth: 1 };
    omp.parentSession = "/sessions/-work/2026-12-14T01-03-22-562Z_01a2.jsonl";

    await omp.emit("session_start");
    await omp.emit("tool_execution_start", {
      toolCallId: "toolu_1",
      toolName: "bash",
      args: { command: "git status" },
    });

    expect(reporter.reported).toEqual([
      {
        session: "01b7",
        event: "session_start",
        folder: "/work",
        process: { pid: 4242, started: "Fri Dec 18 07:30:51 2026" },
        agent: "EnvFixes",
        parent: "01a2",
      },
      { session: "01b7", event: "tool_execution_start", call: "toolu_1", tool: "bash", command: "git status" },
    ]);
  });

  test("reports the process the session runs in, with the start time the system gives it", async () => {
    const { omp, reporter, runner } = makeSUT();

    await omp.emit("session_start");

    expect(runner.ran).toEqual([["/usr/bin/env", "LC_ALL=C", "TZ=UTC", "/bin/ps", "-o", "lstart=", "-p", "4242"]]);
    expect(reporter.reported).toEqual([
      {
        session: "01a2",
        event: "session_start",
        folder: "/work",
        process: { pid: 4242, started: "Fri Dec 18 07:30:51 2026" },
      },
    ]);
  });

  test("reports a start time it cannot read as a failed report, and the session start without its process", async () => {
    const { omp, reporter, runner } = makeSUT();
    runner.outcome = { stdout: "", stderr: "ps: no such process\n", code: 1 };

    await omp.emit("session_start");

    expect(reporter.reported).toEqual([
      { session: "01a2", event: "session_start", folder: "/work" },
      {
        session: "01a2",
        event: "report_failed",
        failed_event: "session_start_process",
        error: "ps exited 1: ps: no such process",
      },
    ]);
  });

  test("reports events in the order omp handed them over while the start time is still being read", async () => {
    const { omp, reporter, runner } = makeSUT();
    const answer = Promise.withResolvers<CommandOutcome>();
    runner.run = () => answer.promise;

    const started = omp.emit("session_start");
    const working = omp.emit("agent_start");
    answer.resolve({ stdout: "Fri Dec 18 07:30:51 2026\n", stderr: "", code: 0 });
    await started;
    await working;

    expect(reporter.reported.map((event) => event.event)).toEqual(["session_start", "agent_start"]);
  });

  test("reads the start time of its process once for every session start", async () => {
    const { omp, reporter, runner } = makeSUT();

    await omp.emit("session_start");
    await omp.emit("session_switch", { reason: "new" });

    expect(runner.ran.length).toBe(1);
    expect(reporter.reported.map((event) => event.event === "session_start" && event.process)).toEqual([
      { pid: 4242, started: "Fri Dec 18 07:30:51 2026" },
      { pid: 4242, started: "Fri Dec 18 07:30:51 2026" },
    ]);
  });

  test("reports a session switch as the start of the new session", async () => {
    const { omp, reporter } = makeSUT();
    omp.sessionId = "01c3";

    await omp.emit("session_switch", { reason: "fork", previousSessionFile: "/sessions/x_01a2.jsonl" });

    expect(reporter.reported).toEqual([
      {
        session: "01c3",
        event: "session_start",
        folder: "/work",
        process: { pid: 4242, started: "Fri Dec 18 07:30:51 2026" },
      },
    ]);
  });

  test("never throws from a handler", () => {
    const { omp, reporter } = makeSUT();
    reporter.report = () => {
      throw new Error("reporter broke");
    };

    expect(() => omp.emit("agent_start")).not.toThrow();
  });

  test("reports an event it could not report as a failed report naming the event and the error", async () => {
    const { omp, reporter } = makeSUT();
    const report = reporter.report.bind(reporter);
    reporter.report = (event) => {
      if (event.event === "agent_start") throw new Error("disk full");
      report(event);
    };

    await omp.emit("agent_start");

    expect(reporter.reported).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "agent_start", error: "disk full" },
    ]);
  });

  test("tells the user once when it cannot report even the failure", async () => {
    const { omp, reporter } = makeSUT();
    reporter.report = () => {
      throw new Error("disk full");
    };

    omp.emit("agent_start");
    await omp.emit("agent_end");

    expect(omp.notified).toEqual([{ message: "pwe cannot report omp events: disk full", type: "error" }]);
  });
});
