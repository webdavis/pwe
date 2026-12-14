import type { HarnessEvent } from "./harness-event.ts";

export function agentEnd(session: string): HarnessEvent[] {
  return [{ session, event: "agent_end", outcome: "done" }];
}
