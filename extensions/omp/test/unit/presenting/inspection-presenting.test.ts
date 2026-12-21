import { describe, expect, test } from "bun:test";
import type { EnvironmentFact, Inspection } from "../../../src/inspection.ts";
import { presentInspection as presentAt } from "../../../src/inspection-presenting.ts";

const presentInspection = (inspection: Inspection) => presentAt(inspection, 1000);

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

  test("names a pull request subject by its repository and number", () => {
    const pull = { type: "pull_request", repository: "example-owner/lantern", number: 25 } as const;

    const lines = presentInspection({ facts: [fact("pull_request.state", "open", pull)], failures: [] });

    expect(lines).toEqual(["pull request example-owner/lantern#25", "  pull_request.state  open"]);
  });

  test("names a subject of an unknown type as unknown, with its type name and its whole subject", () => {
    const lines = presentInspection({
      facts: [fact("image", "alpine", { type: "unknown", name: "container", raw: '{"type":"container","id":"c1"}' })],
      failures: [],
    });

    expect(lines).toEqual(['unknown subject type container {"type":"container","id":"c1"}', "  image  alpine"]);
  });

  test("keeps two unknown subjects of one type apart, marking only the one a failure names", () => {
    const c1 = { type: "unknown", name: "container", raw: '{"type":"container","id":"c1"}' } as const;
    const c2 = { type: "unknown", name: "container", raw: '{"type":"container","id":"c2"}' } as const;

    const lines = presentInspection({
      facts: [fact("image", "alpine", c1), fact("image", "debian", c2)],
      failures: [{ subject: c1, key: "image", kind: "refused", message: "gone" }],
    });

    expect(lines).toEqual([
      'unknown subject type container {"type":"container","id":"c1"}',
      "  image  alpine  (remembered)",
      'unknown subject type container {"type":"container","id":"c2"}',
      "  image  debian",
      'failed: unknown subject type container {"type":"container","id":"c1"} image: gone',
    ]);
  });

  test("shows each failure on its own line after the facts, naming its fact when it has one", () => {
    const lines = presentInspection({
      facts: [fact("cpu.count", 8)],
      failures: [
        { subject: work, key: "git.branch", kind: "refused", message: "git: not a repository\n" },
        { kind: "unavailable", message: "saved facts: disk full" },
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
      failures: [{ subject: work, key: "git.branch", kind: "refused", message: "git: not a repository" }],
    });

    expect(lines).toEqual([
      "folder /work",
      "  git.branch  main  (remembered)",
      "folder /other",
      "  git.branch  dev",
      "failed: folder /work git.branch: git: not a repository",
    ]);
  });

  test("says how long ago a fact was seen once that is a minute or more", () => {
    const minute = 60_000;
    const seen = (key: string, ago: number) => ({ ...fact(key, "x"), observedMs: 1_000_000_000 - ago });
    const facts = [
      seen("now", 0),
      seen("almost", minute - 1),
      seen("minute", minute),
      seen("hours", 3 * 60 * minute),
      seen("days", 49 * 60 * minute),
    ];

    const lines = presentAt({ facts, failures: [] }, 1_000_000_000);

    expect(lines).toEqual([
      "folder /work",
      "  now  x",
      "  almost  x",
      "  minute  x  (seen 1m ago)",
      "  hours  x  (seen 3h ago)",
      "  days  x  (seen 2d ago)",
    ]);
  });
});
