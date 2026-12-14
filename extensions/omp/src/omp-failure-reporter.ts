import type { ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";

export class OmpFailureReporter {
  private told = false;

  constructor(private readonly reporter: HarnessEventReporter) {}

  report(name: string, error: unknown, ctx: ExtensionContext): void {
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
