import type { HarnessEvent } from "../../src/harness-event.ts";
import type { HarnessEventReporter } from "../../src/harness-event-reporter.ts";

export class HarnessEventReporterSpy implements HarnessEventReporter {
  reported: HarnessEvent[] = [];

  report(event: HarnessEvent): void {
    this.reported.push(event);
  }
}
