import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import type { OmpFailureReporter } from "./omp-failure-reporter.ts";
import type { UsageReader } from "./usage-reader.ts";
import type { UsageReporter } from "./usage-reporter.ts";

const EVENTS = ["session_start", "session_switch", "agent_end"] as const;

export class OmpUsageObserver {
  constructor(
    private readonly usage: UsageReporter,
    private readonly failures: OmpFailureReporter,
    private readonly readerOf: (ctx: ExtensionContext) => UsageReader,
  ) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    for (const name of EVENTS) omp.on(name as "agent_end", (_payload, ctx) => void this.handle(ctx));
  }

  private async handle(ctx: ExtensionContext): Promise<void> {
    try {
      if (ctx.agent?.kind === "sub") return;
      await this.usage.report(ctx.sessionManager.getSessionId(), this.readerOf(ctx));
    } catch (error) {
      this.failures.report("usage", error, ctx);
    }
  }
}
