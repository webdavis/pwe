import type { HarnessEvent } from "./harness-event.ts";

interface OmpMessage {
  role?: unknown;
  stopReason?: unknown;
  errorMessage?: unknown;
}

export function agentEnd(session: string, end: { messages?: unknown; willContinue?: boolean }): HarnessEvent[] {
  if (end.willContinue) return [];
  const answer = (end.messages as OmpMessage[]).findLast((message) => message.role === "assistant");
  if (answer?.stopReason === "error")
    return [{ session, event: "agent_end", outcome: "error", error: answer.errorMessage as string }];
  if (answer?.stopReason === "aborted") return [{ session, event: "agent_end", outcome: "aborted" }];
  return [{ session, event: "agent_end", outcome: "done" }];
}
