import { describe, expect, test } from "bun:test";
import { OmpRexSessionStartObserver } from "../../../src/omp-rex-session-start-observer.ts";
import { OmpEventsSpy } from "../../helpers/omp-events-spy.ts";
import { RexSessionStartStub } from "../../helpers/rex-session-start-stub.ts";

function makeSUT() {
  const omp = new OmpEventsSpy();
  const sessionStart = new RexSessionStartStub();
  new OmpRexSessionStartObserver(sessionStart).observe(omp);
  const start = () => omp.emit("before_agent_start", { systemPrompt: ["You are omp."] });
  return { omp, sessionStart, start };
}

describe("OmpRexSessionStartObserver", () => {
  test("adds rex's session-start text after the main agent's system prompt", async () => {
    const { start } = makeSUT();

    expect(await start()).toEqual({ systemPrompt: ["You are omp.", "You're running in a Rex terminal.\n"] });
  });

  test("leaves a subagent's system prompt alone without asking", async () => {
    const { omp, sessionStart, start } = makeSUT();
    omp.agent = { kind: "sub", id: "EnvFixes", name: "task", depth: 1 };

    expect(await start()).toBeUndefined();
    expect(sessionStart.asks).toBe(0);
  });

  test("leaves the system prompt alone when pwe gives no text", async () => {
    const { sessionStart, start } = makeSUT();
    sessionStart.answer = { kind: "text", text: "" };

    expect(await start()).toBeUndefined();
  });
});
