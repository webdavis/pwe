import type { UsageReport } from "./usage-report.ts";

export interface UsageReader {
  read(): Promise<UsageReport | undefined>;
}
