import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import { homedir } from "node:os";
import { join } from "node:path";
import { JournalHarnessEventReporter } from "./journal-harness-event-reporter.ts";
import { NodeFileAppender } from "./node-file-appender.ts";
import { OmpEventObserver } from "./omp-event-observer.ts";
import { SystemClock } from "./system-clock.ts";

export default function (omp: ExtensionAPI): void {
  const state = process.env.XDG_STATE_HOME || join(homedir(), ".local", "state");
  const reporter = new JournalHarnessEventReporter(
    new NodeFileAppender(),
    new SystemClock(),
    join(state, "pwe", "journal"),
  );
  new OmpEventObserver(reporter).observe(omp);
}
