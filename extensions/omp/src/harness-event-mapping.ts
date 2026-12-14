import type { HarnessEvent } from "./harness-event.ts";

export interface OmpSession {
  id: string;
  folder: string;
  agent?: { kind: "main" | "sub"; id: string };
  parentSessionFile?: string;
}

export interface OmpPayload {
  toolCallId?: string;
  toolName?: string;
  args?: unknown;
  isError?: boolean;
}

export function toHarnessEvent(name: string, payload: OmpPayload, session: OmpSession): HarnessEvent | undefined {
  if (name === "agent_start" || name === "agent_end" || name === "session_shutdown")
    return { session: session.id, event: name };
  if (name === "session_start") return sessionStart(session);
  if (name === "tool_execution_start") return toolStart(payload, session);
  if (name === "tool_execution_end")
    return {
      session: session.id,
      event: name,
      call: String(payload.toolCallId),
      tool: String(payload.toolName),
      failed: payload.isError === true,
    };
  return undefined;
}

function sessionStart(session: OmpSession): HarnessEvent {
  const event: HarnessEvent = { session: session.id, event: "session_start", folder: session.folder };
  if (session.agent?.kind !== "sub") return event;
  event.agent = session.agent.id;
  const parent = session.parentSessionFile?.match(/_([^_/]+)\.jsonl$/)?.[1];
  if (parent) event.parent = parent;
  return event;
}

function toolStart(payload: OmpPayload, session: OmpSession): HarnessEvent {
  if (typeof payload.toolCallId !== "string" || typeof payload.toolName !== "string")
    return {
      session: session.id,
      event: "report_failed",
      failed_event: "tool_execution_start",
      error: "omp gave no tool call id or tool name",
    };
  const event: HarnessEvent = {
    session: session.id,
    event: "tool_execution_start",
    call: payload.toolCallId,
    tool: payload.toolName,
  };
  const command = (payload.args as { command?: unknown } | undefined)?.command;
  if (payload.toolName === "bash" && typeof command === "string") event.command = command;
  return event;
}
