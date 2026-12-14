import { describe, expect, test } from "bun:test";
import type { UsageAccount } from "../../../src/usage-report.ts";
import { toUsageEvents } from "../../../src/usage-event-mapping.ts";

function anAccount(overrides: Partial<UsageAccount> = {}): UsageAccount {
  return {
    provider: "anthropic",
    account: "me@example.com",
    plan: "Max 20x",
    inUse: true,
    limits: [{ window: { id: "5h", durationMs: 18_000_000, resetsAtMs: 2_000 }, tier: "fable", usedFraction: 0.42 }],
    ...overrides,
  };
}

describe("toUsageEvents", () => {
  test("maps an account with one window to one usage event", () => {
    const events = toUsageEvents({ accounts: [anAccount()] }, "01a2");

    expect(events).toEqual([
      {
        session: "01a2",
        event: "usage",
        provider: "anthropic",
        account: "me@example.com",
        plan: "Max 20x",
        in_use: true,
        windows: [{ id: "5h", tier: "fable", used_percent: 42, duration_ms: 18_000_000, resets_at_ms: 2_000 }],
      },
    ]);
  });

  test("leaves plan out when the account has none", () => {
    const [event] = toUsageEvents({ accounts: [anAccount({ plan: undefined })] }, "01a2");

    expect(Object.keys(event!)).not.toContain("plan");
  });

  test("leaves tier and reset out of a window that has neither", () => {
    const limits = [{ window: { id: "7d", durationMs: 604_800_000 }, usedFraction: 0.77 }];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows.map(Object.keys)).toEqual([
      ["id", "used_percent", "duration_ms"],
    ]);
  });

  test("leaves the length out of a window whose length is unknown", () => {
    const limits = [{ window: { id: "7d" }, usedFraction: 0.77 }];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows.map(Object.keys)).toEqual([["id", "used_percent"]]);
  });

  test("gives the used share as an unrounded percent", () => {
    const limits = [{ window: { id: "7d", durationMs: 604_800_000 }, usedFraction: 0.055 }];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows[0]!.used_percent).toBe(5.5);
  });

  test("gives a percent free of the noise that multiplying a fraction leaves behind", () => {
    const limits = [{ window: { id: "7d", durationMs: 604_800_000 }, usedFraction: 0.07 }];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows[0]!.used_percent).toBe(7);
  });

  test("leaves out a limit that has no window", () => {
    const limits = [{ usedFraction: 0.5 }, { window: { id: "7d", durationMs: 604_800_000 }, usedFraction: 0.77 }];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows.map((w) => w.id)).toEqual(["7d"]);
  });

  test("leaves out a limit with no used share, since it carries no reading", () => {
    const limits = [
      { window: { id: "5h", durationMs: 18_000_000 } },
      { window: { id: "7d", durationMs: 604_800_000 }, usedFraction: 0.77 },
    ];

    const [event] = toUsageEvents({ accounts: [anAccount({ limits })] }, "01a2");

    expect(event!.event === "usage" && event!.windows.map((w) => w.id)).toEqual(["7d"]);
  });

  test("reports an account that has no name as a failed usage report", () => {
    const accounts = [anAccount({ account: undefined }), anAccount({ provider: "openai-codex" })];

    const events = toUsageEvents({ accounts }, "01a2");

    expect(events.map((e) => (e.event === "usage" ? e.provider : e))).toEqual([
      { session: "01a2", event: "report_failed", failed_event: "usage", error: "the anthropic account has no name" },
      "openai-codex",
    ]);
  });

  test("says whether each account is the one in use", () => {
    const accounts = [anAccount({ inUse: false }), anAccount({ provider: "openai-codex" })];

    const events = toUsageEvents({ accounts }, "01a2");

    expect(events.map((e) => e.event === "usage" && e.in_use)).toEqual([false, true]);
  });
});
