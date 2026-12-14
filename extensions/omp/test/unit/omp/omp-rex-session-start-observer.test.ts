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

  test("warns once that the text could not be sent, and leaves the system prompt alone", async () => {
    const { omp, sessionStart, start } = makeSUT();
    sessionStart.answer = { kind: "failure", message: "pwe rex session-start exited 1: pwe: rex: no server" };

    const first = await start();
    await start();

    expect(first).toBeUndefined();
    expect(omp.notified).toEqual([
      {
        message:
          "rex-session-start: couldn't send Rex's session-start text: pwe rex session-start exited 1: pwe: rex: no server",
        type: "warning",
      },
    ]);
  });

  test("/rex-session-start shows the text sent", async () => {
    const { omp } = makeSUT();

    await omp.runCommand("rex-session-start");

    expect(omp.notified).toEqual([
      {
        message: "rex-session-start: sent Rex's session-start text:\n\nYou're running in a Rex terminal.\n",
        type: "info",
      },
    ]);
  });

  test("/rex-session-start says when nothing was sent, and why", async () => {
    const { omp, sessionStart } = makeSUT();

    sessionStart.answer = { kind: "text", text: "" };
    await omp.runCommand("rex-session-start");
    sessionStart.answer = { kind: "failure", message: "could not run pwe rex session-start: not found" };
    await omp.runCommand("rex-session-start");

    expect(omp.notified.map((notice) => notice.message)).toEqual([
      "rex-session-start: Rex gave no session-start text, so nothing was sent",
      "rex-session-start: couldn't send Rex's session-start text: could not run pwe rex session-start: not found",
    ]);
  });
});
