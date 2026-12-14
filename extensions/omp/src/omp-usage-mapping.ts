import type { OmpUsageLimit, OmpUsageReport } from "./omp-usage-reader.ts";
import type { UsageAccount, UsageLimit, UsageReport } from "./usage-report.ts";

export function toUsageReport(
  reports: OmpUsageReport[],
  provider: string,
  credentialId: number | undefined,
): UsageReport {
  return {
    accounts: reports.map((report) => ({
      provider: report.provider,
      ...identityOf(report),
      inUse: report.provider === provider && report.metadata?.credentialId === credentialId,
      limits: report.limits.map(limitOf),
    })),
  };
}

function identityOf({ metadata }: OmpUsageReport): Pick<UsageAccount, "plan" | "account"> {
  const plan = textOf(metadata?.subscriptionPlan) ?? textOf(metadata?.planType);
  const credential = metadata?.credentialId;
  const account = textOf(metadata?.email) ?? (typeof credential === "number" ? `credential ${credential}` : undefined);
  return { ...(plan === undefined ? {} : { plan }), ...(account === undefined ? {} : { account }) };
}

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function limitOf({ window, amount, scope }: OmpUsageLimit): UsageLimit {
  return {
    ...(window === undefined
      ? {}
      : {
          window: {
            id: window.id,
            ...(window.durationMs === undefined ? {} : { durationMs: window.durationMs }),
            ...(window.resetsAt === undefined ? {} : { resetsAtMs: window.resetsAt }),
          },
        }),
    ...(scope.tier === undefined ? {} : { tier: scope.tier }),
    ...(amount.usedFraction === undefined ? {} : { usedFraction: amount.usedFraction }),
  };
}
