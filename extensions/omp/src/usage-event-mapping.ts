import type { HarnessEvent, UsageEventWindow } from "./harness-event.ts";
import type { UsageLimit, UsageReport } from "./usage-report.ts";

export function toUsageEvents(report: UsageReport, session: string): HarnessEvent[] {
  return report.accounts.map(({ provider, account, plan, inUse, limits }): HarnessEvent => {
    if (account === undefined)
      return { session, event: "report_failed", failed_event: "usage", error: `the ${provider} account has no name` };
    return {
      session,
      event: "usage",
      provider,
      account,
      ...(plan === undefined ? {} : { plan }),
      in_use: inUse,
      windows: limits.flatMap(windowOf),
    };
  });
}

function windowOf({ window, tier, usedFraction }: UsageLimit): UsageEventWindow[] {
  if (!window || usedFraction === undefined) return [];
  return [
    {
      id: window.id,
      ...(tier === undefined ? {} : { tier }),
      used_percent: Math.round(usedFraction * 1e8) / 1e6,
      ...(window.durationMs === undefined ? {} : { duration_ms: window.durationMs }),
      ...(window.resetsAtMs === undefined ? {} : { resets_at_ms: window.resetsAtMs }),
    },
  ];
}
