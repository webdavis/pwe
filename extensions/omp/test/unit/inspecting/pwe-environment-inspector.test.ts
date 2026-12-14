import { describe, expect, test } from "bun:test";
import { PweEnvironmentInspector } from "../../../src/pwe-environment-inspector.ts";
import { CommandRunnerSpy } from "../../helpers/command-runner-spy.ts";

function makeSUT() {
  const runner = new CommandRunnerSpy();
  const inspector = new PweEnvironmentInspector(runner);
  return { inspector, runner };
}

const answer = JSON.stringify({
  version: 1,
  facts: [{ subject: { type: "folder", path: "/work" }, key: "git.branch", value: "main", observed_ms: 1000 }],
  failures: [],
});

describe("PweEnvironmentInspector", () => {
  test("runs pwe env list --output json once and decodes what it printed", async () => {
    const { inspector, runner } = makeSUT();
    runner.outcome = { stdout: answer, stderr: "", code: 0 };

    const inspection = await inspector.inspect();

    expect(runner.ran).toEqual([["pwe", "env", "list", "--output", "json"]]);
    expect(inspection).toEqual({
      facts: [{ subject: { type: "folder", path: "/work" }, key: "git.branch", value: "main", observedMs: 1000 }],
      failures: [],
    });
  });

  test("decodes what pwe printed even when it exits 1 for failures", async () => {
    const { inspector, runner } = makeSUT();
    runner.outcome = { stdout: answer, stderr: "", code: 1 };

    const inspection = await inspector.inspect();

    expect(inspection.facts.map((f) => f.key)).toEqual(["git.branch"]);
  });

  test("turns a usage failure into one refused failure saying why", async () => {
    const { inspector, runner } = makeSUT();
    runner.outcome = { stdout: "", stderr: "error: unexpected argument '--output'\n", code: 2 };

    const inspection = await inspector.inspect();

    expect(inspection).toEqual({
      facts: [],
      failures: [{ kind: "refused", message: "pwe env list exited 2: error: unexpected argument '--output'" }],
    });
  });

  test("turns a runner that fails into one unavailable failure saying why, never throwing", async () => {
    const { inspector, runner } = makeSUT();
    runner.run = async () => {
      throw new Error("pwe: command not found");
    };

    const inspection = await inspector.inspect();

    expect(inspection).toEqual({
      facts: [],
      failures: [{ kind: "unavailable", message: "could not run pwe env list: pwe: command not found" }],
    });
  });
});
