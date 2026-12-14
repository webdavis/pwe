import type { Clock } from "./clock.ts";
import type { OmpSession } from "./harness-event-mapping.ts";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";
import { toUsageEvents } from "./usage-event-mapping.ts";
import type { UsageReader } from "./usage-reader.ts";

const INTERVAL_MS = 60_000;

export class UsageReporting {
  private lastReadMs = -Infinity;

  constructor(
    private readonly reporter: HarnessEventReporter,
    private readonly clock: Clock,
  ) {}

  async notice(name: string, session: OmpSession, reader: UsageReader): Promise<void> {
    if (name !== "session_start" && name !== "agent_end") return;
    if (session.agent?.kind === "sub") return;
    const now = this.clock.now();
    if (now - this.lastReadMs < INTERVAL_MS) return;
    this.lastReadMs = now;
    const report = await reader.read().catch(() => undefined);
    if (!report) return;
    for (const event of toUsageEvents(report, session.id)) this.reporter.report(event);
  }
}
