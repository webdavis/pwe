import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import { homedir } from "node:os";
import { IntervalUsageReporter } from "./interval-usage-reporter.ts";
import { JournalHarnessEventReporter } from "./journal-harness-event-reporter.ts";
import { NodeFileAppender } from "./node-file-appender.ts";
import { OmpCommandRunner } from "./omp-command-runner.ts";
import { OmpEventObserver } from "./omp-event-observer.ts";
import { OmpFailureReporter } from "./omp-failure-reporter.ts";
import { OmpUsageReader } from "./omp-usage-reader.ts";
import { PweEnvCommand } from "./pwe-env-command.ts";
import { PweEnvironmentInspector } from "./pwe-environment-inspector.ts";
import { stateFolder } from "./state-folder.ts";
import { SystemClock } from "./system-clock.ts";

export default function (omp: ExtensionAPI): void {
  const clock = new SystemClock();
  const reporter = new JournalHarnessEventReporter(
    new NodeFileAppender(),
    clock,
    stateFolder(process.env.XDG_STATE_HOME, homedir()),
  );
  new OmpEventObserver(
    reporter,
    new OmpFailureReporter(reporter),
    new IntervalUsageReporter(reporter, clock),
    (ctx) => new OmpUsageReader(ctx),
  ).observe(omp);
  new PweEnvCommand(new PweEnvironmentInspector(new OmpCommandRunner(omp))).register(omp);
}
