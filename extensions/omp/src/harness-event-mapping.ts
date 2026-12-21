import { agentEnd } from "./agent-end-mapping.ts";
import type { HarnessEvent, HarnessProcess } from "./harness-event.ts";

export interface OmpSession {
  id: string;
  folder: string;
  agent?: { kind: "main" | "sub"; id: string };
  parentSessionFile?: string;
  process?: HarnessProcess;
}

export interface OmpPayload {
  toolCallId?: string;
  toolName?: string;
  args?: unknown;
  isError?: boolean;
  messages?: unknown;
  willContinue?: boolean;
}

const CALL_EVENTS = ["tool_execution_start", "tool_execution_end", "tool_approval_requested", "tool_approval_resolved"];
const APPROVAL_WAITS: Record<string, "user_wait_start" | "user_wait_end"> = {
  tool_approval_requested: "user_wait_start",
  tool_approval_resolved: "user_wait_end",
};
const PLAN_REVIEW_WAITS: Record<string, "user_wait_start" | "user_wait_end"> = {
  plan_review_requested: "user_wait_start",
  plan_review_resolved: "user_wait_end",
};

export function toHarnessEvents(name: string, payload: OmpPayload, session: OmpSession): HarnessEvent[] {
  if (name === "agent_start" || name === "session_shutdown") return [{ session: session.id, event: name }];
  if (name === "agent_end") return agentEnd(session.id, payload);
  if (name === "session_start") return [sessionStart(session)];
  const review = PLAN_REVIEW_WAITS[name];
  if (review) return [{ session: session.id, event: review, reason: "plan_review" }];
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
  const approval = APPROVAL_WAITS[name];
  if (approval) return [{ session: session.id, event: approval, reason: "approval", call, tool }];
  if (name === "tool_execution_start")
    return [toolStart(call, tool, payload, session), ...question(session.id, "user_wait_start", call, tool)];
  return [
    ...question(session.id, "user_wait_end", call, tool),
    { session: session.id, event: "tool_execution_end", call, tool, failed: payload.isError === true },
  ];
}

function question(session: string, event: "user_wait_start" | "user_wait_end", call: string, tool: string) {
  return tool === "ask" ? [{ session, event, reason: "question", call, tool } as const] : [];
}

function sessionStart(session: OmpSession): HarnessEvent {
  const event: HarnessEvent = { session: session.id, event: "session_start", folder: session.folder };
  if (session.process) event.process = session.process;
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
