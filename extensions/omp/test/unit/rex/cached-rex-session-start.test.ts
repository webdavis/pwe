import { describe, expect, test } from "bun:test";
import { CachedRexSessionStart } from "../../../src/cached-rex-session-start.ts";
import { RexSessionStartStub } from "../../helpers/rex-session-start-stub.ts";

function makeSUT() {
  const inner = new RexSessionStartStub();
  const sessionStart = new CachedRexSessionStart(inner);
  return { sessionStart, inner };
}

describe("CachedRexSessionStart", () => {
  test("asks once and keeps the text it was given", async () => {
    const { sessionStart, inner } = makeSUT();

    await sessionStart.text();
    const answer = await sessionStart.text();

    expect(inner.asks).toBe(1);
    expect(answer).toEqual(inner.answer);
  });
});
