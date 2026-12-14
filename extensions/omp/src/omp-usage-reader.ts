import { toUsageReport } from "./omp-usage-mapping.ts";
import type { UsageReader } from "./usage-reader.ts";
import type { UsageReport } from "./usage-report.ts";

export interface OmpUsageLimit {
  scope: { provider?: string; tier?: string };
  window?: { id: string; durationMs?: number; resetsAt?: number };
  amount: { usedFraction?: number };
}

export interface OmpUsageReport {
  provider: string;
  limits: OmpUsageLimit[];
  metadata?: Record<string, unknown>;
}

export interface OmpUsageContext {
  model: { provider: string } | undefined;
  sessionManager: { getSessionId(): string };
  modelRegistry: {
    getProviderBaseUrl?(provider: string): string | undefined;
    authStorage: {
      usage: {
        reports(options: {
          baseUrlResolver: (provider: string) => string | undefined;
        }): Promise<OmpUsageReport[] | null>;
      };
      oauth: { accounts(provider: string, sessionId?: string): { credentialId: number; active: boolean }[] };
    };
  };
}

export class OmpUsageReader implements UsageReader {
  constructor(private readonly omp: OmpUsageContext) {}

  async read(): Promise<UsageReport | undefined> {
    const { model, sessionManager, modelRegistry } = this.omp;
    if (!model) return undefined;
    const accounts = modelRegistry.authStorage.oauth.accounts(model.provider, sessionManager.getSessionId());
    const account = accounts.find((candidate) => candidate.active) ?? (accounts.length === 1 ? accounts[0] : undefined);
    const reports = await modelRegistry.authStorage.usage.reports({
      baseUrlResolver: (provider) => modelRegistry.getProviderBaseUrl?.(provider),
    });
    return reports ? toUsageReport(reports, model.provider, account?.credentialId) : undefined;
  }
}
