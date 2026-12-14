import type { OmpUsageLimit, OmpUsageReport } from "./omp-usage-reader.ts";
import type { UsageLimit, UsageReport } from "./usage-report.ts";

export function toUsageReport(
  reports: OmpUsageReport[],
  provider: string,
  credentialId: number | undefined,
): UsageReport {
  return {
    accounts: reports.map((report) => ({
      provider: report.provider,
      inUse: report.provider === provider && report.metadata?.credentialId === credentialId,
      limits: report.limits.map(limitOf),
    })),
  };
}

function limitOf({ window, amount, scope }: OmpUsageLimit): UsageLimit {
  return {
    ...(window === undefined
      ? {}
      : {
          window: {
            id: window.id,
            durationMs: window.durationMs ?? 0,
            ...(window.resetsAt === undefined ? {} : { resetsAtMs: window.resetsAt }),
          },
        }),
    ...(scope.tier === undefined ? {} : { tier: scope.tier }),
    ...(amount.usedFraction === undefined ? {} : { usedFraction: amount.usedFraction }),
  };
}
