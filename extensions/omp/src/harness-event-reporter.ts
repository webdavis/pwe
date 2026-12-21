import type { HarnessEvent } from "./harness-event.ts";

export interface HarnessEventReporter {
  report(event: HarnessEvent): void;
}
