import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import type { HarnessEventReporter } from "./harness-event-reporter.ts";

const EVENTS = [
  "session_start",
  "session_switch",
  "agent_start",
  "agent_end",
  "tool_execution_start",
  "tool_execution_end",
  "session_shutdown",
] as const;

export class OmpEventObserver {
  constructor(private readonly reporter: HarnessEventReporter) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    for (const name of EVENTS) omp.on(name as "agent_start", () => {});
  }
}
