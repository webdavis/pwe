import { describe, expect, test } from "bun:test";
import type { OmpSession } from "../../../src/harness-event-mapping.ts";
import { UsageReporting } from "../../../src/usage-reporting.ts";
import { ClockStub } from "../../helpers/clock-stub.ts";
import { HarnessEventReporterSpy } from "../../helpers/harness-event-reporter-spy.ts";
import { UsageReaderStub } from "../../helpers/usage-reader-stub.ts";

const main: OmpSession = { id: "01a2", folder: "/work", agent: { kind: "main", id: "Main" } };

function makeSUT() {
  const reporter = new HarnessEventReporterSpy();
  const clock = new ClockStub();
  const reader = new UsageReaderStub();
  const sut = new UsageReporting(reporter, clock);
  return { sut, reporter, clock, reader };
}

describe("UsageReporting", () => {
  test("reports the usage it reads when a session starts", async () => {
    const { sut, reporter, reader } = makeSUT();

    await sut.notice("session_start", main, reader);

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
});
