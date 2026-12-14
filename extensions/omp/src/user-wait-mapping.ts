import type { HarnessEvent } from "./harness-event.ts";

export function userWaitStart(session: string, call: string, tool: string): HarnessEvent[] {
  return [{ session, event: "user_wait_start", reason: "approval", call, tool }];
}
