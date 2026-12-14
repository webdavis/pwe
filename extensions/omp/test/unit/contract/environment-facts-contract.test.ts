import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { decodeInspection } from "../../../src/inspection-decoding.ts";

const contract = readFileSync(new URL("../../../../../contract/environment-facts.json", import.meta.url), "utf8");

describe("the pinned environment facts contract", () => {
  test("decodes every fact, value shape and failure in it", () => {
    const inspection = decodeInspection(contract);

    const work = { type: "folder", path: "/work" } as const;
    expect(inspection).toEqual({
      facts: [
        { subject: work, key: "git.branch", value: 'feat/"quoted"', observedMs: 1765670400000 },
        {
          subject: work,
          key: "machine.memory",
          value: { total_bytes: 16, used_bytes: 8.5 },
          observedMs: 1765670400000,
        },
      ],
      failures: [
        { subject: work, key: "git.branch", message: "git: not a repository\n" },
        { message: "saved facts: disk full" },
      ],
    });
  });
});
