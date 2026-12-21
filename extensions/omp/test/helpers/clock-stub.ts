import type { Clock } from "../../src/clock.ts";

export class ClockStub implements Clock {
  time = 0;

  now(): number {
    return this.time;
  }
}
