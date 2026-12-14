import type { UsageReader } from "./usage-reader.ts";

export interface UsageReporter {
  report(session: string, reader: UsageReader): Promise<void>;
}
