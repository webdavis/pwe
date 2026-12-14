import type { RexSessionStart, RexSessionStartAnswer } from "./rex-session-start.ts";

export class CachedRexSessionStart implements RexSessionStart {
  private answer: RexSessionStartAnswer | undefined;

  constructor(private readonly inner: RexSessionStart) {}

  async text(): Promise<RexSessionStartAnswer> {
    this.answer ??= await this.inner.text();
    return this.answer;
  }
}
