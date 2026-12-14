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
import { SystemClock } from "./system-clock.ts";

export default function (omp: ExtensionAPI): void {
  const clock = new SystemClock();
  const reporter = new JournalHarnessEventReporter(
    new NodeFileAppender(),
    clock,
    stateFolder(process.env.XDG_STATE_HOME, homedir()),
  );
  const failures = new OmpFailureReporter(reporter);
  new OmpEventObserver(reporter, failures).observe(omp);
  new OmpUsageObserver(new IntervalUsageReporter(reporter, clock), failures, (ctx) => new OmpUsageReader(ctx)).observe(
    omp,
  );
  const runner = new OmpCommandRunner(omp);
  new PweEnvCommand(new PweEnvironmentInspector(runner)).register(omp);
  new OmpRexSessionStartObserver(new CachedRexSessionStart(new PweRexSessionStart(runner), clock)).observe(omp);
}
