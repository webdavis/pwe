import { describe, expect, test } from "bun:test";
import { IntervalUsageReporter } from "../../../src/interval-usage-reporter.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { UsageReaderStub } from "../../helpers/usage-reader-stub.ts";

function makeSUT() {
  const reporter = new HarnessEventReporterSpy();
  const clock = new ClockStub();
  const reader = new UsageReaderStub();
  const sut = new IntervalUsageReporter(reporter, clock);
  return { sut, reporter, clock, reader };
}

describe("IntervalUsageReporter", () => {
  test("reports the usage it reads for the session", async () => {
    const { sut, reporter, reader } = makeSUT();

    await sut.report("01a2", reader);

    expect(reporter.reported).toEqual([
      {
        session: "01a2",
        event: "usage",
        provider: "anthropic",
        account: "me@example.com",
        in_use: true,
        windows: [{ id: "5h", used_percent: 42, duration_ms: 18_000_000 }],
      },
    ]);
  });

  test("reads usage at most once every 60 seconds", async () => {
    const { sut, clock, reader } = makeSUT();

    for (const time of [1_000, 60_999, 61_000, 120_000]) {
      clock.time = time;
      await sut.report("01a2", reader);
    }

    expect(reader.reads).toBe(2);
  });

  test("writes nothing when the read finds no usage", async () => {
    const { sut, reporter, reader } = makeSUT();
    reader.report = undefined;

    await sut.report("01a2", reader);

    expect(reporter.reported).toEqual([]);
  });

  test("writes nothing and lets a read that fails reach its caller", async () => {
    const { sut, reporter, reader } = makeSUT();
    reader.read = async () => {
      throw new Error("usage endpoint down");
    };

    await expect(sut.report("01a2", reader)).rejects.toThrow("usage endpoint down");
    expect(reporter.reported).toEqual([]);
  });

  test("waits 60 seconds after a read that failed", async () => {
    const { sut, clock, reader } = makeSUT();
    let reads = 0;
    reader.read = async () => {
      reads += 1;
      throw new Error("usage endpoint down");
    };

    for (const time of [1_000, 30_000, 61_000]) {
      clock.time = time;
      await sut.report("01a2", reader).catch(() => undefined);
    }

    expect(reads).toBe(2);
  });
});
