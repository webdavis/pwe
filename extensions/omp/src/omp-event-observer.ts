import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import type { CommandRunner } from "./command-runner.ts";
import type { HarnessProcess } from "./harness-event.ts";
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
  private reported: Promise<void> = Promise.resolve();
  private started: Promise<HarnessProcess> | undefined;

  constructor(
    private readonly reporter: HarnessEventReporter,
    private readonly failures: OmpFailureReporter,
    private readonly pid: number,
    private readonly runner: CommandRunner,
  ) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    for (const name of EVENTS)
      omp.on(name as "agent_start", (payload, ctx) => this.handle(name, payload as OmpPayload, ctx));
  }

  private handle(name: string, payload: OmpPayload, ctx: ExtensionContext): Promise<void> {
    this.reported = this.reported.then(() =>
      name === "session_start" || name === "session_switch"
        ? this.start(name, payload, ctx)
        : this.report(name, payload, ctx, sessionOf(ctx)),
    );
    return this.reported;
  }

  private async start(name: string, payload: OmpPayload, ctx: ExtensionContext): Promise<void> {
    let process: HarnessProcess | undefined;
    let failure: unknown;
    try {
      process = await (this.started ??= this.process());
    } catch (error) {
      failure = error;
    }
    this.report(name, payload, ctx, { ...sessionOf(ctx), process });
    if (process === undefined) this.failures.report("session_start_process", failure, ctx);
  }

  private async process(): Promise<HarnessProcess> {
    const outcome = await this.runner.run([
      "/usr/bin/env",
      "LC_ALL=C",
      "TZ=UTC",
      "/bin/ps",
      "-o",
      "lstart=",
      "-p",
      String(this.pid),
    ]);
    if (outcome.code !== 0) throw new Error(`ps exited ${outcome.code}: ${outcome.stderr.trim()}`);
    return { pid: this.pid, started: outcome.stdout.trim() };
  }

  private report(name: string, payload: OmpPayload, ctx: ExtensionContext, session: OmpSession): void {
    try {
      for (const event of toHarnessEvents(name === "session_switch" ? "session_start" : name, payload, session))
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
