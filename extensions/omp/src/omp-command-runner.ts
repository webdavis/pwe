import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import type { CommandOutcome, CommandRunner } from "./command-runner.ts";

export class OmpCommandRunner implements CommandRunner {
  constructor(private readonly omp: Pick<ExtensionAPI, "exec">) {}

  async run([command, ...args]: string[]): Promise<CommandOutcome> {
    const { stdout, stderr, code } = await this.omp.exec(command!, args);
    return { stdout, stderr, code };
  }
}
