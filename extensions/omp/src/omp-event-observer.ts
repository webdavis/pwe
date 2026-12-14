import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import { toHarnessEvents, type OmpPayload, type OmpSession } from "./harness-event-mapping.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";
import type { OmpFailureReporter } from "./omp-failure-reporter.ts";

const EVENTS = [
  "session_start",
  "session_switch",
  "agent_start",
  "agent_end",
  "tool_execution_start",
  "tool_execution_end",
  "session_shutdown",
  "tool_approval_requested",
  "tool_approval_resolved",
  "plan_review_requested",
  "plan_review_resolved",
] as const;

export class OmpEventObserver {
  constructor(
    private readonly reporter: HarnessEventReporter,
    private readonly failures: OmpFailureReporter,
  ) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    for (const name of EVENTS)
      omp.on(name as "agent_start", (payload, ctx) => this.handle(name, payload as OmpPayload, ctx));
  }

  private handle(name: string, payload: OmpPayload, ctx: ExtensionContext): void {
    try {
      for (const event of toHarnessEvents(name === "session_switch" ? "session_start" : name, payload, sessionOf(ctx)))
        this.reporter.report(event);
    } catch (error) {
      this.failures.report(name, error, ctx);
    }
  }
}

function sessionOf(ctx: ExtensionContext): OmpSession {
  return {
    id: ctx.sessionManager.getSessionId(),
    folder: ctx.cwd,
    agent: ctx.agent,
    parentSessionFile: ctx.sessionManager.getHeader()?.parentSession,
  };
}
