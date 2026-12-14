import { describe, expect, test } from "bun:test";
import type { UsageAccount } from "../../../src/usage-report.ts";
import { toUsageEvents } from "../../../src/usage-event-mapping.ts";

function anAccount(overrides: Partial<UsageAccount> = {}): UsageAccount {
  return {
    provider: "anthropic",
    email: "me@example.com",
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
});
