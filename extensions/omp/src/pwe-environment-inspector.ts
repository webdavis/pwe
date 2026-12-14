import type { CommandOutcome, CommandRunner } from "./command-runner.ts";
import type { EnvironmentInspector } from "./environment-inspector.ts";
import type { FailureKind, Inspection } from "./inspection.ts";
import { decodeInspection } from "./inspection-decoding.ts";

export class PweEnvironmentInspector implements EnvironmentInspector {
  constructor(private readonly runner: CommandRunner) {}

  async inspect(): Promise<Inspection> {
    let outcome: CommandOutcome;
    try {
      outcome = await this.runner.run(["pwe", "env", "list", "--output", "json"]);
    } catch (error) {
      return failed("unavailable", `could not run pwe env list: ${(error as Error).message}`);
    }
    if (outcome.code !== 0 && outcome.code !== 1)
      return failed("unknown", `pwe env list exited ${outcome.code}: ${outcome.stderr.trim()}`);
    return decodeInspection(outcome.stdout);
  }
}

function failed(kind: FailureKind, message: string): Inspection {
  return { facts: [], failures: [{ kind, message }] };
}
