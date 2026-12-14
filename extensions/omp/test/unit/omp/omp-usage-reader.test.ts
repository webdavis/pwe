import { describe, expect, test } from "bun:test";
import { OmpUsageReader } from "../../../src/omp-usage-reader.ts";
import { OmpUsageSpy } from "../../helpers/omp-usage-spy.ts";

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
});
