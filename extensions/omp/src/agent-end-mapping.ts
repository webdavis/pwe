import type { HarnessEvent } from "./harness-event.ts";

interface OmpMessage {
  role?: unknown;
  stopReason?: unknown;
  errorMessage?: unknown;
}

export function agentEnd(session: string, end: { messages?: unknown; willContinue?: boolean }): HarnessEvent[] {
  if (end.willContinue) return [];
  if (!Array.isArray(end.messages)) return [failed(session, "omp gave no messages")];
  const answer = (end.messages as OmpMessage[]).findLast((message) => message?.role === "assistant");
  if (answer?.stopReason === "error")
    return typeof answer.errorMessage === "string"
      ? [{ session, event: "agent_end", outcome: "error", error: answer.errorMessage }]
      : [failed(session, "omp gave no error message")];
  if (answer?.stopReason === "aborted") return [{ session, event: "agent_end", outcome: "aborted" }];
  return [{ session, event: "agent_end", outcome: "done" }];
}

function failed(session: string, error: string): HarnessEvent {
  return { session, event: "report_failed", failed_event: "agent_end", error };
}
