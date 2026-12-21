import { describe, expect, test } from "bun:test";
import { PweEnvCommand } from "../../../src/pwe-env-command.ts";
import { EnvironmentInspectorStub } from "../../helpers/environment-inspector-stub.ts";

type Handler = (args: string, ctx: never) => Promise<void>;

function makeSUT() {
  const inspector = new EnvironmentInspectorStub();
  const commands = new Map<string, Handler>();
  const notified: [string, string | undefined][] = [];
  new PweEnvCommand(inspector, () => 1000).register({
    registerCommand: (name: string, options: { handler: Handler }) => commands.set(name, options.handler),
  });
  const ctx = { ui: { notify: (message: string, type?: string) => notified.push([message, type]) } };
  const run = () => commands.get("pwe-env")!("", ctx as never);
  return { inspector, notified, run };
}

describe("PweEnvCommand", () => {
  test("/pwe-env prints the presented inspection", async () => {
    const { inspector, notified, run } = makeSUT();
    inspector.inspection = {
      facts: [{ subject: { type: "folder", path: "/work" }, key: "git.branch", value: "main", observedMs: 1000 }],
      failures: [{ kind: "unavailable", message: "saved facts: disk full" }],
    };

    await run();

    expect(notified).toEqual([["folder /work\n  git.branch  main\nfailed: saved facts: disk full", "info"]]);
  });
});
