import { agentEnd } from "./agent-end-mapping.ts";
import type { HarnessEvent } from "./harness-event.ts";
import { userWaitStart } from "./user-wait-mapping.ts";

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
  messages?: unknown;
  willContinue?: boolean;
}

const CALL_EVENTS = ["tool_execution_start", "tool_execution_end", "tool_approval_requested"];

export function toHarnessEvents(name: string, payload: OmpPayload, session: OmpSession): HarnessEvent[] {
  if (name === "agent_start" || name === "session_shutdown") return [{ session: session.id, event: name }];
  if (name === "agent_end") return agentEnd(session.id, payload);
  if (name === "session_start") return [sessionStart(session)];
  if (!CALL_EVENTS.includes(name)) return [];
  const call = payload.toolCallId;
  const tool = payload.toolName;
  if (typeof call !== "string" || typeof tool !== "string")
    return [
      {
        session: session.id,
        event: "report_failed",
        failed_event: name,
        error: "omp gave no tool call id or tool name",
      },
    ];
  if (name === "tool_approval_requested") return userWaitStart(session.id, call, tool);
  if (name === "tool_execution_start") return [toolStart(call, tool, payload, session)];
  return [{ session: session.id, event: "tool_execution_end", call, tool, failed: payload.isError === true }];
}

function sessionStart(session: OmpSession): HarnessEvent {
  const event: HarnessEvent = { session: session.id, event: "session_start", folder: session.folder };
  if (session.agent?.kind !== "sub") return event;
  event.agent = session.agent.id;
  const parent = session.parentSessionFile?.match(/_([^_/]+)\.jsonl$/)?.[1];
  if (parent) event.parent = parent;
  return event;
}

function toolStart(call: string, tool: string, payload: OmpPayload, session: OmpSession): HarnessEvent {
  const event: HarnessEvent = { session: session.id, event: "tool_execution_start", call, tool };
  const command = (payload.args as { command?: unknown } | undefined)?.command;
  if (payload.toolName === "bash" && typeof command === "string") event.command = command;
  return event;
}
