import { describe, expect, test } from "bun:test";
import { toHarnessEvents, type OmpSession } from "../../../src/harness-event-mapping.ts";

const session: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };

describe("toHarnessEvents for waits on the user", () => {
  test("maps tool_approval_requested to the start of a wait for approval of that call", () => {
    const events = toHarnessEvents("tool_approval_requested", { toolCallId: "toolu_2", toolName: "bash" }, session);

    expect(events).toEqual([
      { session: "01a2", event: "user_wait_start", reason: "approval", call: "toolu_2", tool: "bash" },
    ]);
  });

  test("maps tool_approval_resolved to the end of the wait for approval of that call", () => {
    const events = toHarnessEvents("tool_approval_resolved", { toolCallId: "toolu_2", toolName: "bash" }, session);

    expect(events).toEqual([
      { session: "01a2", event: "user_wait_end", reason: "approval", call: "toolu_2", tool: "bash" },
    ]);
  });

  test("maps an approval without a call id or tool name to a failed report", () => {
    const events = toHarnessEvents("tool_approval_requested", { toolName: "bash" }, session);

    expect(events).toEqual([
      {
        session: "01a2",
        event: "report_failed",
        failed_event: "tool_approval_requested",
        error: "omp gave no tool call id or tool name",
      },
    ]);
  });

  test("maps the start of an ask call to the call and the start of a wait for an answer to it", () => {
    const events = toHarnessEvents("tool_execution_start", { toolCallId: "toolu_3", toolName: "ask" }, session);

    expect(events).toEqual([
      { session: "01a2", event: "tool_execution_start", call: "toolu_3", tool: "ask" },
      { session: "01a2", event: "user_wait_start", reason: "question", call: "toolu_3", tool: "ask" },
    ]);
  });

  test("maps the end of an ask call to the end of the wait for its answer and the call's end", () => {
    const events = toHarnessEvents(
      "tool_execution_end",
      { toolCallId: "toolu_3", toolName: "ask", isError: false },
      session,
    );

    expect(events).toEqual([
      { session: "01a2", event: "user_wait_end", reason: "question", call: "toolu_3", tool: "ask" },
      { session: "01a2", event: "tool_execution_end", call: "toolu_3", tool: "ask", failed: false },
    ]);
  });

  test("maps plan_review_requested to the start of a wait for a review of the plan", () => {
    const events = toHarnessEvents("plan_review_requested", {}, session);

    expect(events).toEqual([{ session: "01a2", event: "user_wait_start", reason: "plan_review" }]);
  });

  test("maps plan_review_resolved to the end of the wait for a review of the plan", () => {
    const events = toHarnessEvents("plan_review_resolved", {}, session);

    expect(events).toEqual([{ session: "01a2", event: "user_wait_end", reason: "plan_review" }]);
  });
});
