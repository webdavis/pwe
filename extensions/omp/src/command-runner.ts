export interface CommandOutcome {
  stdout: string;
  stderr: string;
  code: number;
}

export interface CommandRunner {
  run(words: string[]): Promise<CommandOutcome>;
}
