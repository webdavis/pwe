import { describe, expect, test } from "bun:test";
import { OmpEventObserver } from "../../../src/omp-event-observer.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { OmpEventsSpy } from "../../helpers/omp-events-spy.ts";

function makeSUT() {
  const omp = new OmpEventsSpy();
  const reporter = new HarnessEventReporterSpy();
  new OmpEventObserver(reporter).observe(omp);
  return { omp, reporter };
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
});
