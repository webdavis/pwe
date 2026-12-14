import type { HarnessEvent, UsageEventWindow } from "./harness-event.ts";
import type { UsageLimit, UsageReport } from "./usage-report.ts";

export function toUsageEvents(report: UsageReport, session: string): HarnessEvent[] {
  return report.accounts.map((account) => ({
    session,
    event: "usage",
    provider: account.provider,
    account: account.email!,
    ...(account.plan === undefined ? {} : { plan: account.plan }),
    in_use: true,
    windows: account.limits.flatMap(windowOf),
  }));
}

function windowOf({ window, tier, usedFraction }: UsageLimit): UsageEventWindow[] {
  if (!window || usedFraction === undefined) return [];
  return [
    {
      id: window.id,
      ...(tier === undefined ? {} : { tier }),
      used_percent: usedFraction * 100,
      duration_ms: window.durationMs,
      ...(window.resetsAtMs === undefined ? {} : { resets_at_ms: window.resetsAtMs }),
    },
  ];
}
