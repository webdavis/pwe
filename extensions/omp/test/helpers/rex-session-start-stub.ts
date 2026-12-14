import type { RexSessionStart, RexSessionStartAnswer } from "../../src/rex-session-start.ts";

export class RexSessionStartStub implements RexSessionStart {
  answer: RexSessionStartAnswer = { kind: "text", text: "You're running in a Rex terminal.\n" };
  asks = 0;

  async text(): Promise<RexSessionStartAnswer> {
    this.asks += 1;
    return this.answer;
  }
}
