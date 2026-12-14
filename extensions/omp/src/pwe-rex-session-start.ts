import type { CommandOutcome, CommandRunner } from "./command-runner.ts";
import type { RexSessionStart, RexSessionStartAnswer } from "./rex-session-start.ts";

export class PweRexSessionStart implements RexSessionStart {
  constructor(private readonly runner: CommandRunner) {}

  async text(): Promise<RexSessionStartAnswer> {
    let outcome: CommandOutcome;
    try {
      outcome = await this.runner.run(["pwe", "rex", "session-start", "--agent", "omp"]);
    } catch (error) {
      return { kind: "failure", message: `could not run pwe rex session-start: ${(error as Error).message}` };
    }
    if (outcome.code !== 0)
      return { kind: "failure", message: `pwe rex session-start exited ${outcome.code}: ${outcome.stderr.trim()}` };
    return { kind: "text", text: outcome.stdout };
  }
}
