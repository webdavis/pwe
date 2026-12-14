import type { CommandOutcome, CommandRunner } from "./command-runner.ts";
import type { EnvironmentInspector } from "./environment-inspector.ts";
import type { Inspection } from "./inspection.ts";
import { decodeInspection } from "./inspection-decoding.ts";

export class PweEnvironmentInspector implements EnvironmentInspector {
  constructor(private readonly runner: CommandRunner) {}

  async inspect(): Promise<Inspection> {
    let outcome: CommandOutcome;
    try {
      outcome = await this.runner.run(["pwe", "env", "list", "--output", "json"]);
    } catch (error) {
      return failed(`could not run pwe env list: ${(error as Error).message}`);
    }
    if (outcome.code !== 0 && outcome.code !== 1)
      return failed(`pwe env list exited ${outcome.code}: ${outcome.stderr.trim()}`);
    return decodeInspection(outcome.stdout);
  }
}

function failed(message: string): Inspection {
  return { facts: [], failures: [{ kind: "unknown", message }] };
}
