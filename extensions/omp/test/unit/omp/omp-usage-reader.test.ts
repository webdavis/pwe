import { describe, expect, test } from "bun:test";
import { OmpUsageReader } from "../../../src/omp-usage-reader.ts";
import { aLimit, aReport, OmpUsageSpy } from "../../helpers/omp-usage-spy.ts";

const FIRST = aReport({ metadata: { credentialId: 1 }, limits: [aLimit({ amount: { usedFraction: 0.4 } })] });
const SECOND = aReport({ metadata: { credentialId: 2 }, limits: [aLimit({ amount: { usedFraction: 0.7 } })] });

function makeSUT() {
  const omp = new OmpUsageSpy();
  const sut = new OmpUsageReader(omp);
  return { sut, omp };
}

describe("OmpUsageReader", () => {
  test("asks omp for this session's accounts and for usage limited to no provider, with a base address", async () => {
    const { sut, omp } = makeSUT();

    await sut.read();

    expect(omp.messages).toEqual([
      { accounts: ["anthropic", "session-1"] },
      { reports: { limitedTo: {}, baseUrl: "https://anthropic.example" } },
    ]);
  });

  test("reads nothing without a model", async () => {
    const { sut, omp } = makeSUT();
    omp.model = undefined;

    expect([await sut.read(), omp.messages]).toEqual([undefined, []]);
  });

  test("turns the usage limits of the only report into the limits of the account in use", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [
      aReport({
        limits: [
          aLimit(),
          aLimit({ scope: { provider: "anthropic", tier: "fable" }, window: { id: "5h" } }),
          aLimit({ window: undefined, amount: {} }),
        ],
      }),
    ];

    expect(await sut.read()).toEqual({
      accounts: [
        {
          provider: "anthropic",
          inUse: true,
          limits: [
            { window: { id: "7d", durationMs: 604_800_000, resetsAtMs: 1_000 }, usedFraction: 0.45 },
            { window: { id: "5h", durationMs: 0 }, tier: "fable", usedFraction: 0.45 },
            {},
          ],
        },
      ],
    });
  });

  test("marks the account in use", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [FIRST, SECOND];
    omp.accounts = [
      { credentialId: 1, active: false },
      { credentialId: 2, active: true },
    ];

    const report = await sut.read();

    expect(report?.accounts.find(({ inUse }) => inUse)?.limits[0]?.usedFraction).toBe(0.7);
  });

  test("marks the only account in use before any request has used it", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [FIRST];
    omp.accounts = [{ credentialId: 1, active: false }];

    const report = await sut.read();

    expect(report?.accounts.map(({ inUse }) => inUse)).toEqual([true]);
  });

  test("marks no account in use while several are logged in and none is in use", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [FIRST, SECOND];
    omp.accounts = [
      { credentialId: 1, active: false },
      { credentialId: 2, active: false },
    ];

    const report = await sut.read();

    expect(report?.accounts.map(({ inUse }) => inUse)).toEqual([false, false]);
  });

  test("gives every logged-in account, and marks only this session's in use", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [FIRST, aReport({ provider: "openai-codex", metadata: { credentialId: 1 } })];
    omp.accounts = [{ credentialId: 1, active: true }];

    const report = await sut.read();

    expect(report?.accounts.map(({ provider, inUse }) => ({ provider, inUse }))).toEqual([
      { provider: "anthropic", inUse: true },
      { provider: "openai-codex", inUse: false },
    ]);
  });

  test("gives a Claude account's plan and names the account by its email", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [aReport({ metadata: { subscriptionPlan: "Max 20x", email: "owner@example.com" } })];

    const report = await sut.read();

    expect(report?.accounts[0]).toMatchObject({ plan: "Max 20x", account: "owner@example.com" });
  });

  test("names an account without an email by omp's credential id", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [aReport({ metadata: { credentialId: 3 } })];

    const report = await sut.read();

    expect(report?.accounts[0]?.account).toBe("credential 3");
  });

  test("gives a Codex account's plan", async () => {
    const { sut, omp } = makeSUT();
    omp.reports = [aReport({ provider: "openai-codex", metadata: { planType: "pro" } })];

    const report = await sut.read();

    expect(report?.accounts[0]?.plan).toBe("pro");
  });
});
