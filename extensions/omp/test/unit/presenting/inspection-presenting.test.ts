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

  test("groups facts under one line per subject, sessions named by harness and session", () => {
    const session = { type: "session", harness: "omp", session: "01a2" } as const;
    const facts = [fact("git.branch", "main"), fact("agent.state", "busy", session), fact("cpu.count", 8)];

    const lines = presentInspection({ facts, failures: [] });

    expect(lines).toEqual([
      "folder /work",
      "  git.branch  main",
      "  cpu.count  8",
      "session omp 01a2",
      "  agent.state  busy",
    ]);
  });

  test("shows named pieces as name=value pairs, naming nested pieces by their path", () => {
    const value = { total_bytes: 16, used: { bytes: 8.5, label: "half" } };

    const lines = presentInspection({ facts: [fact("machine.memory", value)], failures: [] });

    expect(lines).toEqual(["folder /work", "  machine.memory  total_bytes=16 used.bytes=8.5 used.label=half"]);
  });

  test("names the machine subject machine", () => {
    const lines = presentInspection({ facts: [fact("cpu.count", 8, { type: "machine" })], failures: [] });

    expect(lines).toEqual(["machine", "  cpu.count  8"]);
  });

  test("names an account subject by its provider and account", () => {
    const account = { type: "account", provider: "anthropic", account: "me@example.com" } as const;

    const lines = presentInspection({ facts: [fact("usage.5h", 42, account)], failures: [] });

    expect(lines).toEqual(["account anthropic me@example.com", "  usage.5h  42"]);
  });

  test("names a subject of an unknown type as unknown, with its type name", () => {
    const lines = presentInspection({
      facts: [fact("image", "alpine", { type: "unknown", name: "container" })],
      failures: [],
    });

    expect(lines).toEqual(["unknown subject type container", "  image  alpine"]);
  });

  test("shows each failure on its own line after the facts, naming its fact when it has one", () => {
    const lines = presentInspection({
      facts: [fact("cpu.count", 8)],
      failures: [
        { subject: work, key: "git.branch", message: "git: not a repository\n" },
        { message: "saved facts: disk full" },
      ],
    });

    expect(lines).toEqual([
      "folder /work",
      "  cpu.count  8",
      "failed: folder /work git.branch: git: not a repository",
      "failed: saved facts: disk full",
    ]);
  });

  test("marks a fact as remembered when a failure names it", () => {
    const lines = presentInspection({
      facts: [fact("git.branch", "main"), fact("git.branch", "dev", { type: "folder", path: "/other" })],
      failures: [{ subject: work, key: "git.branch", message: "git: not a repository" }],
    });

    expect(lines).toEqual([
      "folder /work",
      "  git.branch  main  (remembered)",
      "folder /other",
      "  git.branch  dev",
      "failed: folder /work git.branch: git: not a repository",
    ]);
  });
});
