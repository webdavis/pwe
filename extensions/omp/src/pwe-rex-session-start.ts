import type { CommandRunner } from "./command-runner.ts";
import type { RexSessionStart, RexSessionStartAnswer } from "./rex-session-start.ts";

export class PweRexSessionStart implements RexSessionStart {
  constructor(private readonly runner: CommandRunner) {}

  async text(): Promise<RexSessionStartAnswer> {
    const outcome = await this.runner.run(["pwe", "rex", "session-start", "--agent", "omp"]);
    return { kind: "text", text: outcome.stdout };
  }
}
