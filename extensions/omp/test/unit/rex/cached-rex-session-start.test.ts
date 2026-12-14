import { describe, expect, test } from "bun:test";
import { CachedRexSessionStart } from "../../../src/cached-rex-session-start.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { RexSessionStartStub } from "../../helpers/rex-session-start-stub.ts";

function makeSUT() {
  const inner = new RexSessionStartStub();
  const clock = new ClockStub();
  const sessionStart = new CachedRexSessionStart(inner, clock);
  return { sessionStart, inner, clock };
}

describe("CachedRexSessionStart", () => {
  test("asks once and keeps the text it was given", async () => {
    const { sessionStart, inner, clock } = makeSUT();

    await sessionStart.text();
    clock.time = 3_600_000;
    const answer = await sessionStart.text();

    expect(inner.asks).toBe(1);
    expect(answer).toEqual(inner.answer);
  });

  test("asks again after a failure only once a minute has passed", async () => {
    const { sessionStart, inner, clock } = makeSUT();
    inner.answer = { kind: "failure", message: "pwe rex session-start exited 1: pwe: rex: no server" };
    clock.time = 1_000;
    await sessionStart.text();

    clock.time = 60_999;
    await sessionStart.text();
    const asksWithinTheMinute = inner.asks;
    clock.time = 61_000;
    await sessionStart.text();

    expect(asksWithinTheMinute).toBe(1);
    expect(inner.asks).toBe(2);
  });
});
