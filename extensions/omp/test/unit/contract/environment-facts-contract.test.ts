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
        {
          subject: { type: "pull_request", repository: "example-owner/lantern", number: 25 },
          key: "pull_request.checks",
          value: "failure",
          observedMs: 1765670400000,
        },
      ],
      failures: [
        { message: "git.branch: git: not a repository\n" },
        { message: "saved facts: disk full" },
        { message: "machine.memory: memory_pressure: unreadable answer" },
        { message: "journal: session 01a2 lost events 2 to 3" },
        { message: "git.branch: not saved: disk full" },
      ],
    });
  });
});
