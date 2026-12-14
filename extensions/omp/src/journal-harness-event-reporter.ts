import type { Clock } from "./clock.ts";
import type { FileAppender } from "./file-appender.ts";
import type { HarnessEvent } from "./harness-event.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";

export class JournalHarnessEventReporter implements HarnessEventReporter {
  private sequence = 0;
  private at = -Infinity;

  constructor(
    private readonly appender: FileAppender,
    private readonly clock: Clock,
    private readonly folder: string,
  ) {}

  report(event: HarnessEvent): void {
    this.sequence += 1;
    this.at = Math.max(this.clock.now(), this.at + 1);
    const line = { version: 1, sequence: this.sequence, at_ms: this.at, harness: "omp", ...event };
    this.appender.append(`${this.folder}/omp-${event.session}.jsonl`, `${JSON.stringify(line)}\n`);
  }
}
