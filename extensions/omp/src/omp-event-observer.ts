import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import { toHarnessEvent, type OmpPayload, type OmpSession } from "./harness-event-mapping.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";
import type { OmpFailureReporter } from "./omp-failure-reporter.ts";
import type { UsageReader } from "./usage-reader.ts";
import type { UsageReporting } from "./usage-reporting.ts";

const EVENTS = [
  "session_start",
  "session_switch",
  "agent_start",
  "agent_end",
  "tool_execution_start",
  "tool_execution_end",
  "session_shutdown",
] as const;

export class OmpEventObserver {
  constructor(
    private readonly reporter: HarnessEventReporter,
    private readonly failures: OmpFailureReporter,
    private readonly usage: UsageReporting,
    private readonly readerOf: (ctx: ExtensionContext) => UsageReader,
  ) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    for (const name of EVENTS)
      omp.on(name as "agent_start", (payload, ctx) => this.handle(name, payload as OmpPayload, ctx));
  }

  private handle(name: string, payload: OmpPayload, ctx: ExtensionContext): void {
    try {
      const journalName = name === "session_switch" ? "session_start" : name;
      const session = sessionOf(ctx);
      const event = toHarnessEvent(journalName, payload, session);
      if (event) this.reporter.report(event);
      if ((journalName === "session_start" || journalName === "agent_end") && session.agent?.kind !== "sub")
        this.usage.report(session.id, this.readerOf(ctx)).catch((error) => this.failures.report("usage", error, ctx));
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
