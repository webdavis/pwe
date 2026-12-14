import type { HarnessEvent } from "./harness-event.ts";

export interface OmpSession {
  id: string;
  folder: string;
  agent?: { kind: "main" | "sub"; id: string };
}

export function toHarnessEvent(name: string, payload: object, session: OmpSession): HarnessEvent | undefined {
  if (name === "agent_start" || name === "agent_end" || name === "session_shutdown")
    return { session: session.id, event: name };
  return undefined;
}
