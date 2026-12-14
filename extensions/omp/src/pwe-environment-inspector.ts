import type { CommandRunner } from "./command-runner.ts";
import type { EnvironmentInspector } from "./environment-inspector.ts";
import type { Inspection } from "./inspection.ts";
import { decodeInspection } from "./inspection-decoding.ts";

export class PweEnvironmentInspector implements EnvironmentInspector {
  constructor(private readonly runner: CommandRunner) {}

  async inspect(): Promise<Inspection> {
    const outcome = await this.runner.run(["pwe", "env", "list", "--output", "json"]);
    return decodeInspection(outcome.stdout);
  }
}
