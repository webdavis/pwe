import { describe, expect, test } from "bun:test";
import { PweRexSessionStart } from "../../../src/pwe-rex-session-start.ts";
import { CommandRunnerSpy } from "../../helpers/command-runner-spy.ts";

function makeSUT() {
  const runner = new CommandRunnerSpy();
  const sessionStart = new PweRexSessionStart(runner);
  return { sessionStart, runner };
}

describe("PweRexSessionStart", () => {
  test("runs pwe rex session-start for omp once and answers with what it printed", async () => {
    const { sessionStart, runner } = makeSUT();
    runner.outcome = { stdout: "You're running in a Rex terminal.\n", stderr: "", code: 0 };

    const answer = await sessionStart.text();

    expect(runner.ran).toEqual([["pwe", "rex", "session-start", "--agent", "omp"]]);
    expect(answer).toEqual({ kind: "text", text: "You're running in a Rex terminal.\n" });
  });

  test("answers a pwe that exits with an error with a failure saying why", async () => {
    const { sessionStart, runner } = makeSUT();
    runner.outcome = { stdout: "", stderr: "pwe: rex: no server\n", code: 1 };

    const answer = await sessionStart.text();

    expect(answer).toEqual({ kind: "failure", message: "pwe rex session-start exited 1: pwe: rex: no server" });
  });

  test("answers a pwe that cannot be run with a failure saying why, never throwing", async () => {
    const { sessionStart, runner } = makeSUT();
    runner.run = async () => {
      throw new Error("pwe: command not found");
    };

    const answer = await sessionStart.text();

    expect(answer).toEqual({ kind: "failure", message: "could not run pwe rex session-start: pwe: command not found" });
  });
});
