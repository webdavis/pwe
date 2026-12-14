import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import { toHarnessEvent, type OmpPayload, type OmpSession } from "./harness-event-mapping.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";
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
  private told = false;

  constructor(
    private readonly reporter: HarnessEventReporter,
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
      this.usage
        .notice(journalName, session, this.readerOf(ctx))
        .catch((error) => this.reportFailure("usage", error, ctx));
    } catch (error) {
      this.reportFailure(name, error, ctx);
    }
  }

  private reportFailure(name: string, error: unknown, ctx: ExtensionContext): void {
    try {
      this.reporter.report({
        session: ctx.sessionManager.getSessionId(),
        event: "report_failed",
        failed_event: name,
        error: error instanceof Error ? error.message : String(error),
      });
    } catch (failure) {
      if (!this.told)
        ctx.ui.notify(
          `pwe cannot report omp events: ${failure instanceof Error ? failure.message : String(failure)}`,
          "error",
        );
      this.told = true;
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
