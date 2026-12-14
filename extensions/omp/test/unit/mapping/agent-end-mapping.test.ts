import { describe, expect, test } from "bun:test";
import { toHarnessEvents, type OmpSession } from "../../../src/harness-event-mapping.ts";

const session: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };

function assistant(stopReason: string, errorMessage?: string) {
  return { role: "assistant", content: [{ type: "text", text: "All set." }], stopReason, errorMessage };
}

describe("toHarnessEvents for agent_end", () => {
  test("reports an agent whose last answer completed as done", () => {
    const events = toHarnessEvents(
      "agent_end",
      { messages: [{ role: "user", content: "hi" }, assistant("stop")] },
      session,
    );

    expect(events).toEqual([{ session: "01a2", event: "agent_end", outcome: "done" }]);
  });

  test("reports an agent whose last answer failed as an error with omp's message", () => {
    const events = toHarnessEvents(
      "agent_end",
      { messages: [assistant("stop"), assistant("error", "529 overloaded")] },
      session,
    );

    expect(events).toEqual([{ session: "01a2", event: "agent_end", outcome: "error", error: "529 overloaded" }]);
  });

  test("reports an agent whose last answer was aborted as aborted, not as an error", () => {
    const events = toHarnessEvents("agent_end", { messages: [assistant("aborted", "Interrupted by user")] }, session);

    expect(events).toEqual([{ session: "01a2", event: "agent_end", outcome: "aborted" }]);
  });

  test("reports nothing for an agent_end that omp will continue", () => {
    const events = toHarnessEvents("agent_end", { messages: [assistant("stop")], willContinue: true }, session);

    expect(events).toEqual([]);
  });

  test("maps an agent_end without messages to a failed report", () => {
    const events = toHarnessEvents("agent_end", {}, session);

    expect(events).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "agent_end", error: "omp gave no messages" },
    ]);
  });

  test("maps an agent_end whose failed answer has no message to a failed report", () => {
    const events = toHarnessEvents("agent_end", { messages: [assistant("error")] }, session);

    expect(events).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "agent_end", error: "omp gave no error message" },
    ]);
  });
});
