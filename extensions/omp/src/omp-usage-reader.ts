import { toUsageReport } from "./omp-usage-mapping.ts";
import type { OmpUsageContext } from "./omp-usage.ts";
import type { UsageReader } from "./usage-reader.ts";
import type { UsageReport } from "./usage-report.ts";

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
