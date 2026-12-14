import type { HarnessEvent } from "./harness-event.ts";
import type { UsageReport } from "./usage-report.ts";

export function toUsageEvents(report: UsageReport, session: string): HarnessEvent[] {
  return report.accounts.map((account) => ({
    session,
    event: "usage",
    provider: account.provider,
    account: account.email!,
    ...(account.plan === undefined ? {} : { plan: account.plan }),
    in_use: true,
    windows: account.limits.map((limit) => ({
      id: limit.window!.id,
      ...(limit.tier === undefined ? {} : { tier: limit.tier }),
      used_percent: limit.usedFraction! * 100,
      duration_ms: limit.window!.durationMs,
      ...(limit.window!.resetsAtMs === undefined ? {} : { resets_at_ms: limit.window!.resetsAtMs }),
    })),
  }));
}
