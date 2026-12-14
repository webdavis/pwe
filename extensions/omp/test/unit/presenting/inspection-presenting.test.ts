import { describe, expect, test } from "bun:test";
import type { EnvironmentFact } from "../../../src/inspection.ts";
import { presentInspection } from "../../../src/inspection-presenting.ts";

const work = { type: "folder", path: "/work" } as const;

function fact(
  key: string,
  value: EnvironmentFact["value"],
  subject: EnvironmentFact["subject"] = work,
): EnvironmentFact {
  return { subject, key, value, observedMs: 1000 };
}

describe("presentInspection", () => {
  test("shows each fact as its key and value under a line naming its subject", () => {
    const lines = presentInspection({ facts: [fact("git.branch", "main"), fact("cpu.count", 8)], failures: [] });

    expect(lines).toEqual(["folder /work", "  git.branch  main", "  cpu.count  8"]);
  });
});
