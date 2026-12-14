import { describe, expect, test } from "bun:test";
import { toHarnessEvents, type OmpSession } from "../../../src/harness-event-mapping.ts";

const mainSession: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };

describe("toHarnessEvents", () => {
  test("maps agent_start to an event with no extra fields", () => {
    const events = toHarnessEvents("agent_start", {}, mainSession);

    expect(events).toEqual([{ session: "01a2", event: "agent_start" }]);
  });

  test("maps agent_end to an event with no extra fields", () => {
    const events = toHarnessEvents("agent_end", {}, mainSession);

    expect(events).toEqual([{ session: "01a2", event: "agent_end" }]);
  });

  test("maps session_shutdown to an event with no extra fields", () => {
    const events = toHarnessEvents("session_shutdown", {}, mainSession);

    expect(events).toEqual([{ session: "01a2", event: "session_shutdown" }]);
  });

  test("maps session_start to an event carrying the session's folder", () => {
    const events = toHarnessEvents("session_start", {}, mainSession);

    expect(events).toEqual([{ session: "01a2", event: "session_start", folder: "/work" }]);
  });

  test("maps a subagent's session_start to an event naming the agent and its parent session", () => {
    const subagent: OmpSession = {
      id: "01b7",
      folder: "/work",
      agent: { kind: "sub", id: "EnvFixes" },
      parentSessionFile: "/home/.omp/agent/sessions/-work/2026-12-14T01-03-22-562Z_01a2.jsonl",
    };

    const events = toHarnessEvents("session_start", {}, subagent);

    expect(events).toEqual([
      {
        session: "01b7",
        event: "session_start",
        folder: "/work",
        agent: "EnvFixes",
        parent: "01a2",
      },
    ]);
  });

  test("leaves parent out when the subagent's parent session file names no session id", () => {
    const subagent: OmpSession = { id: "01b7", folder: "/work", agent: { kind: "sub", id: "EnvFixes" } };

    const events = toHarnessEvents("session_start", {}, subagent);

    expect(events).toEqual([{ session: "01b7", event: "session_start", folder: "/work", agent: "EnvFixes" }]);
  });

  test("leaves agent and parent out for a forked main session", () => {
    const fork: OmpSession = { ...mainSession, parentSessionFile: "/s/2026-12-14T01-03-22-562Z_01a1.jsonl" };

    const events = toHarnessEvents("session_start", {}, fork);

    expect(events).toEqual([{ session: "01a2", event: "session_start", folder: "/work" }]);
  });

  test("maps tool_execution_start to an event naming the call and the tool", () => {
    const events = toHarnessEvents(
      "tool_execution_start",
      { toolCallId: "toolu_1", toolName: "read", args: { path: "a.ts" } },
      mainSession,
    );

    expect(events).toEqual([{ session: "01a2", event: "tool_execution_start", call: "toolu_1", tool: "read" }]);
  });

  test("adds the full command to a bash tool_execution_start", () => {
    const command = `git commit -m "${"x".repeat(500)}"`;

    const events = toHarnessEvents(
      "tool_execution_start",
      { toolCallId: "toolu_1", toolName: "bash", args: { command } },
      mainSession,
    );

    expect(events).toEqual([
      { session: "01a2", event: "tool_execution_start", call: "toolu_1", tool: "bash", command },
    ]);
  });

  test("maps tool_execution_end to an event saying whether the tool failed", () => {
    const events = toHarnessEvents(
      "tool_execution_end",
      { toolCallId: "toolu_1", toolName: "bash", isError: true },
      mainSession,
    );

    expect(events).toEqual([
      {
        session: "01a2",
        event: "tool_execution_end",
        call: "toolu_1",
        tool: "bash",
        failed: true,
      },
    ]);
  });

  test("maps a tool_execution_start without a call id or tool name to a failed report", () => {
    const events = toHarnessEvents("tool_execution_start", { toolName: "read" }, mainSession);

    expect(events).toEqual([
      {
        session: "01a2",
        event: "report_failed",
        failed_event: "tool_execution_start",
        error: "omp gave no tool call id or tool name",
      },
    ]);
  });

  test("maps a tool_execution_end without a call id or tool name to a failed report", () => {
    const events = toHarnessEvents("tool_execution_end", { toolCallId: "toolu_1", isError: false }, mainSession);

    expect(events).toEqual([
      {
        session: "01a2",
        event: "report_failed",
        failed_event: "tool_execution_end",
        error: "omp gave no tool call id or tool name",
      },
    ]);
  });

  test("ignores events outside the journal's six", () => {
    expect(toHarnessEvents("turn_end", {}, mainSession)).toEqual([]);
  });
});
