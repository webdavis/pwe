import { describe, expect, test } from "bun:test";
import { OmpUsageReader } from "../../../src/omp-usage-reader.ts";
import { aLimit, aReport, OmpUsageSpy } from "../../helpers/omp-usage-spy.ts";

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
});
