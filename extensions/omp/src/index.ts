import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import { homedir } from "node:os";
import { CachedRexSessionStart } from "./cached-rex-session-start.ts";
import { IntervalUsageReporter } from "./interval-usage-reporter.ts";
import { JournalHarnessEventReporter } from "./journal-harness-event-reporter.ts";
import { NodeFileAppender } from "./node-file-appender.ts";
import { OmpCommandRunner } from "./omp-command-runner.ts";
import { OmpEventObserver } from "./omp-event-observer.ts";
import { OmpFailureReporter } from "./omp-failure-reporter.ts";
import { OmpRexSessionStartObserver } from "./omp-rex-session-start-observer.ts";
import { OmpUsageObserver } from "./omp-usage-observer.ts";
import { OmpUsageReader } from "./omp-usage-reader.ts";
import { PweEnvCommand } from "./pwe-env-command.ts";
import { PweEnvironmentInspector } from "./pwe-environment-inspector.ts";
import { PweRexSessionStart } from "./pwe-rex-session-start.ts";
import { stateFolder } from "./state-folder.ts";

export default function (omp: ExtensionAPI): void {
  const reporter = new JournalHarnessEventReporter(
    new NodeFileAppender(),
    Date.now,
    stateFolder(process.env.XDG_STATE_HOME, homedir()),
  );
  const failures = new OmpFailureReporter(reporter);
  const runner = new OmpCommandRunner(omp);
  new OmpEventObserver(reporter, failures, process.pid, runner).observe(omp);
  new OmpUsageObserver(
    new IntervalUsageReporter(reporter, Date.now),
    failures,
    (ctx) => new OmpUsageReader(ctx),
  ).observe(omp);
  new PweEnvCommand(new PweEnvironmentInspector(runner), Date.now).register(omp);
  new OmpRexSessionStartObserver(new CachedRexSessionStart(new PweRexSessionStart(runner), Date.now)).observe(omp);
}
