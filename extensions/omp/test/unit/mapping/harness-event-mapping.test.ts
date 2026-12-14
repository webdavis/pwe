import { describe, expect, test } from "bun:test";
import { toHarnessEvent, type OmpSession } from "../../../src/harness-event-mapping.ts";

const mainSession: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };

describe("toHarnessEvent", () => {
  test("maps agent_start to an event with no extra fields", () => {
    const event = toHarnessEvent("agent_start", {}, mainSession);

    expect(event).toEqual({ session: "01a2", event: "agent_start" });
  });

  test("maps agent_end to an event with no extra fields", () => {
    const event = toHarnessEvent("agent_end", {}, mainSession);

    expect(event).toEqual({ session: "01a2", event: "agent_end" });
  });

  test("maps session_shutdown to an event with no extra fields", () => {
    const event = toHarnessEvent("session_shutdown", {}, mainSession);

    expect(event).toEqual({ session: "01a2", event: "session_shutdown" });
  });

  test("maps session_start to an event carrying the session's folder", () => {
    const event = toHarnessEvent("session_start", {}, mainSession);

    expect(event).toEqual({ session: "01a2", event: "session_start", folder: "/work" });
  });
});
