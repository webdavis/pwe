import type { CommandRunner } from "./command-runner.ts";
import type { EnvironmentInspector } from "./environment-inspector.ts";
import type { Inspection } from "./inspection.ts";
import { decodeInspection } from "./inspection-decoding.ts";

export class PweEnvironmentInspector implements EnvironmentInspector {
  constructor(private readonly runner: CommandRunner) {}

  async inspect(): Promise<Inspection> {
    const outcome = await this.runner.run(["pwe", "env", "list", "--output", "json"]);
    if (outcome.code !== 0 && outcome.code !== 1)
      return failed(`pwe env list exited ${outcome.code}: ${outcome.stderr.trim()}`);
    return decodeInspection(outcome.stdout);
  }
}

function failed(message: string): Inspection {
  return { facts: [], failures: [{ message }] };
}
