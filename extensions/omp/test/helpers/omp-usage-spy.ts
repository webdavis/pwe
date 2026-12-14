import type { OmpUsageContext, OmpUsageLimit, OmpUsageReport } from "../../src/omp-usage-reader.ts";

export function aLimit(overrides: Partial<OmpUsageLimit> = {}): OmpUsageLimit {
  return {
    scope: { provider: "anthropic" },
    window: { id: "7d", durationMs: 604_800_000, resetsAt: 1_000 },
    amount: { usedFraction: 0.45 },
    ...overrides,
  };
}

export function aReport(overrides: Partial<OmpUsageReport> = {}): OmpUsageReport {
  return { provider: "anthropic", limits: [aLimit()], ...overrides };
}

export class OmpUsageSpy implements OmpUsageContext {
  messages: object[] = [];
  reports: OmpUsageReport[] | null = [];
  accounts: { credentialId: number; active: boolean }[] = [];
  model: { provider: string } | undefined = { provider: "anthropic" };
  sessionManager = { getSessionId: () => "session-1" };
  modelRegistry: OmpUsageContext["modelRegistry"] = {
    getProviderBaseUrl: (provider) => `https://${provider}.example`,
    authStorage: {
      usage: {
        reports: async ({ baseUrlResolver, ...limitedTo }) => {
          this.messages.push({ reports: { limitedTo, baseUrl: baseUrlResolver("anthropic") } });
          return this.reports;
        },
      },
      oauth: {
        accounts: (provider, sessionId) => {
          this.messages.push({ accounts: [provider, sessionId] });
          return this.accounts;
        },
      },
    },
  };
}
