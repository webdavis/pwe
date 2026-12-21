import type { RexSessionStart, RexSessionStartAnswer } from "./rex-session-start.ts";

const RETRY_AFTER_FAILURE_MS = 60_000;

export class CachedRexSessionStart implements RexSessionStart {
  private answer: RexSessionStartAnswer | undefined;
  private answeredMs = 0;

  constructor(
    private readonly inner: RexSessionStart,
    private readonly currentTime: () => number,
  ) {}

  async text(): Promise<RexSessionStartAnswer> {
    if (
      !this.answer ||
      (this.answer.kind === "failure" && this.currentTime() - this.answeredMs >= RETRY_AFTER_FAILURE_MS)
    ) {
      this.answer = await this.inner.text();
      this.answeredMs = this.currentTime();
    }
    return this.answer;
  }
}
