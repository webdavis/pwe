import type { Clock } from "./clock.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";
import { toUsageEvents } from "./usage-event-mapping.ts";
import type { UsageReader } from "./usage-reader.ts";
import type { UsageReporter } from "./usage-reporter.ts";

const INTERVAL_MS = 60_000;

export class IntervalUsageReporter implements UsageReporter {
  private lastReadMs = -Infinity;

  constructor(
    private readonly reporter: HarnessEventReporter,
    private readonly clock: Clock,
  ) {}

  async report(session: string, reader: UsageReader): Promise<void> {
    const now = this.clock.now();
    if (now - this.lastReadMs < INTERVAL_MS) return;
    this.lastReadMs = now;
    const report = await reader.read();
    if (!report) return;
    for (const event of toUsageEvents(report, session)) this.reporter.report(event);
  }
}
