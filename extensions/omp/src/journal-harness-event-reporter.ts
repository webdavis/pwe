import type { Clock } from "./clock.ts";
import type { FileAppender } from "./file-appender.ts";
import type { HarnessEvent } from "./harness-event.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";

export class JournalHarnessEventReporter implements HarnessEventReporter {
  private readonly journals = new Map<string, { sequence: number; at: number }>();

  constructor(
    private readonly appender: FileAppender,
    private readonly clock: Clock,
    private readonly folder: string,
  ) {}

  report(event: HarnessEvent): void {
    const last = this.journals.get(event.session) ?? { sequence: 0, at: -Infinity };
    const next = { sequence: last.sequence + 1, at: Math.max(this.clock.now(), last.at + 1) };
    this.journals.set(event.session, next);
    const line = { version: 1, sequence: next.sequence, at_ms: next.at, harness: "omp", ...event };
    try {
      this.appender.append(`${this.folder}/omp-${event.session}.jsonl`, `${JSON.stringify(line)}\n`);
    } catch {}
  }
}
