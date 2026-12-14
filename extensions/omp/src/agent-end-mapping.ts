import type { HarnessEvent } from "./harness-event.ts";

interface OmpMessage {
  role?: unknown;
  stopReason?: unknown;
  errorMessage?: unknown;
}

export function agentEnd(session: string, messages: unknown): HarnessEvent[] {
  const answer = (messages as OmpMessage[]).findLast((message) => message.role === "assistant");
  if (answer?.stopReason === "error")
    return [{ session, event: "agent_end", outcome: "error", error: answer.errorMessage as string }];
  return [{ session, event: "agent_end", outcome: "done" }];
}
