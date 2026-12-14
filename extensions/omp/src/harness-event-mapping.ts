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
  if (name === "tool_execution_start")
    return { session: session.id, event: name, call: String(payload.toolCallId), tool: String(payload.toolName) };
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
