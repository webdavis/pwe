import { describe, expect, test } from "bun:test";
import { OmpCommandRunner } from "../../../src/omp-command-runner.ts";

function makeSUT() {
  const calls: [string, string[]][] = [];
  const omp = {
    exec: async (command: string, args: string[]) => {
      calls.push([command, args]);
      return { stdout: "{}", stderr: "warn", code: 1, killed: false };
    },
  };
  return { runner: new OmpCommandRunner(omp), calls };
}

describe("OmpCommandRunner", () => {
  test("runs the first word with the rest as its arguments through omp and returns what it printed", async () => {
    const { runner, calls } = makeSUT();

    const outcome = await runner.run(["pwe", "env", "list"]);

    expect(calls).toEqual([["pwe", ["env", "list"]]]);
    expect(outcome).toEqual({ stdout: "{}", stderr: "warn", code: 1 });
  });
});
