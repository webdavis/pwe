import type { Clock } from "./clock.ts";
import type { FileAppender } from "./file-appender.ts";
import type { HarnessEvent } from "./harness-event.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";

export class JournalHarnessEventReporter implements HarnessEventReporter {
  private readonly journals = new Map<string, { sequence: number; at: number }>();

  constructor(
    private readonly appender: FileAppender,
    private readonly clock: Clock,
    private readonly stateFolder: string | undefined,
  ) {}

  report(event: HarnessEvent): void {
    if (this.stateFolder === undefined)
      throw new Error("pwe has no state folder: XDG_STATE_HOME is not an absolute path and the home folder is unknown");
    const last = this.journals.get(event.session) ?? { sequence: 0, at: -Infinity };
    const next = { sequence: last.sequence + 1, at: Math.max(this.clock.now(), last.at + 1) };
    this.journals.set(event.session, next);
    const line = { version: 1, sequence: next.sequence, at_ms: next.at, harness: "omp", ...event };
    this.appender.append(`${this.stateFolder}/journal/omp-${event.session}.jsonl`, `${JSON.stringify(line)}\n`);
  }
}
