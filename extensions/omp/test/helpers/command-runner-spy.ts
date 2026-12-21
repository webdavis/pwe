import type { CommandOutcome, CommandRunner } from "../../src/command-runner.ts";

export class CommandRunnerSpy implements CommandRunner {
  ran: string[][] = [];
  outcome: CommandOutcome = { stdout: "", stderr: "", code: 0 };

  async run(words: string[]): Promise<CommandOutcome> {
    this.ran.push(words);
    return this.outcome;
  }
}
