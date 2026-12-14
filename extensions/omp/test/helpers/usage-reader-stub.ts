import type { UsageReader } from "../../src/usage-reader.ts";
import type { UsageReport } from "../../src/usage-report.ts";

export class UsageReaderStub implements UsageReader {
  reads = 0;
  report: UsageReport | undefined = {
    accounts: [
      {
        provider: "anthropic",
        account: "me@example.com",
        inUse: true,
        limits: [{ window: { id: "5h", durationMs: 18_000_000 }, usedFraction: 0.42 }],
      },
    ],
  };

  async read(): Promise<UsageReport | undefined> {
    this.reads += 1;
    return this.report;
  }
}
