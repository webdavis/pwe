import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import { homedir } from "node:os";
import { JournalHarnessEventReporter } from "./journal-harness-event-reporter.ts";
import { NodeFileAppender } from "./node-file-appender.ts";
import { OmpEventObserver } from "./omp-event-observer.ts";
import { stateFolder } from "./state-folder.ts";
import { SystemClock } from "./system-clock.ts";

export default function (omp: ExtensionAPI): void {
  const reporter = new JournalHarnessEventReporter(
    new NodeFileAppender(),
    new SystemClock(),
    stateFolder(process.env.XDG_STATE_HOME, homedir()),
  );
  new OmpEventObserver(reporter).observe(omp);
}
