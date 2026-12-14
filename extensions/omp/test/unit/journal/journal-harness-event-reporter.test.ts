import { describe, expect, test } from "bun:test";
import { JournalHarnessEventReporter } from "../../../src/journal-harness-event-reporter.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { FileAppenderSpy } from "../../helpers/file-appender-spy.ts";

function makeSUT() {
  const appender = new FileAppenderSpy();
  const clock = new ClockStub();
  const reporter = new JournalHarnessEventReporter(appender, clock, "/state/pwe");
  return { reporter, appender, clock };
}

describe("JournalHarnessEventReporter", () => {
  test("appends one version 1 line to the session's journal", () => {
    const { reporter, appender, clock } = makeSUT();
    clock.time = 1765670400000;

    reporter.report({ session: "01a2", event: "session_start", folder: "/work" });

    expect(appender.appended).toEqual([
      {
        path: "/state/pwe/journal/omp-01a2.jsonl",
        text: '{"version":1,"sequence":1,"at_ms":1765670400000,"harness":"omp","session":"01a2","event":"session_start","folder":"/work"}\n',
      },
    ]);
  });

  test("numbers each line one more than the last", () => {
    const { reporter, appender, clock } = makeSUT();

    for (const event of ["agent_start", "agent_start", "session_shutdown"] as const) {
      clock.time += 10;
      reporter.report({ session: "01a2", event });
    }

    expect(appender.lines("/state/pwe/journal/omp-01a2.jsonl").map((l) => l.sequence)).toEqual([1, 2, 3]);
  });

  test("keeps at_ms strictly rising when the clock stalls or steps back", () => {
    const { reporter, appender, clock } = makeSUT();

    for (const time of [1000, 1000, 990, 1005]) {
      clock.time = time;
      reporter.report({ session: "01a2", event: "agent_start" });
    }

    expect(appender.lines("/state/pwe/journal/omp-01a2.jsonl").map((l) => l.at_ms)).toEqual([1000, 1001, 1002, 1005]);
  });

  test("starts a separate journal, numbered from 1, for each session", () => {
    const { reporter, appender, clock } = makeSUT();
    clock.time = 1000;

    reporter.report({ session: "01a2", event: "agent_start" });
    reporter.report({ session: "01a2", event: "agent_end", outcome: "done" });
    clock.time = 500;
    reporter.report({ session: "01b7", event: "session_start", folder: "/work" });
    reporter.report({ session: "01a2", event: "session_shutdown" });

    const at = (path: string) => appender.lines(path).map((l) => [l.sequence, l.at_ms]);
    expect(at("/state/pwe/journal/omp-01a2.jsonl")).toEqual([
      [1, 1000],
      [2, 1001],
      [3, 1002],
    ]);
    expect(at("/state/pwe/journal/omp-01b7.jsonl")).toEqual([[1, 500]]);
  });

  test("lets an append that fails reach its caller", () => {
    const { reporter, appender } = makeSUT();
    appender.append = () => {
      throw new Error("disk full");
    };

    expect(() => reporter.report({ session: "01a2", event: "agent_start" })).toThrow("disk full");
  });

  test("fails every report, appending nothing, when pwe has no state folder", () => {
    const appender = new FileAppenderSpy();
    const reporter = new JournalHarnessEventReporter(appender, new ClockStub(), undefined);

    expect(() => reporter.report({ session: "01a2", event: "agent_start" })).toThrow(
      "pwe has no state folder: XDG_STATE_HOME is not an absolute path and the home folder is unknown",
    );
    expect(appender.appended).toEqual([]);
  });
});
