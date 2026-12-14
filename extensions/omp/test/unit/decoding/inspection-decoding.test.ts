import { describe, expect, test } from "bun:test";
import { decodeInspection } from "../../../src/inspection-decoding.ts";

const folder = { type: "folder", path: "/work" };

function answer(facts: object[], failures: object[] = []): string {
  return JSON.stringify({ version: 1, facts, failures });
}

describe("decodeInspection", () => {
  test("decodes a fact whose value is text", () => {
    const text = answer([{ subject: folder, key: "git.branch", value: "main", observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection).toEqual({
      facts: [{ subject: { type: "folder", path: "/work" }, key: "git.branch", value: "main", observedMs: 1000 }],
      failures: [],
    });
  });

  test("decodes a fact whose value is a number", () => {
    const text = answer([{ subject: folder, key: "cpu.count", value: 8.5, observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.value)).toEqual([8.5]);
  });

  test("decodes a fact whose value is named pieces, each itself a value", () => {
    const value = { total_bytes: 16, used: { bytes: 8.5, label: "half" } };
    const text = answer([{ subject: folder, key: "machine.memory", value, observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.value)).toEqual([value]);
  });

  test("decodes a session subject", () => {
    const subject = { type: "session", harness: "omp", session: "01a2" };
    const text = answer([{ subject, key: "agent.state", value: "busy", observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.subject)).toEqual([{ type: "session", harness: "omp", session: "01a2" }]);
  });

  test("decodes a machine subject", () => {
    const text = answer([{ subject: { type: "machine" }, key: "cpu.count", value: 8, observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.subject)).toEqual([{ type: "machine" }]);
  });

  test("decodes an account subject", () => {
    const subject = { type: "account", provider: "anthropic", account: "me@example.com" };
    const text = answer([{ subject, key: "usage.5h", value: 42, observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.subject)).toEqual([
      { type: "account", provider: "anthropic", account: "me@example.com" },
    ]);
  });

  test("decodes a pull request subject", () => {
    const subject = { type: "pull_request", repository: "example-owner/lantern", number: 25 };
    const text = answer([{ subject, key: "pull_request.state", value: "open", observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.subject)).toEqual([
      { type: "pull_request", repository: "example-owner/lantern", number: 25 },
    ]);
  });

  test("keeps a subject of a type it does not know as unknown, naming the type and keeping it whole", () => {
    const subject = { type: "container", id: "c1" };
    const text = answer([{ subject, key: "image", value: "alpine", observed_ms: 1000 }]);

    const inspection = decodeInspection(text);

    expect(inspection.facts.map((f) => f.subject)).toEqual([
      { type: "unknown", name: "container", raw: '{"type":"container","id":"c1"}' },
    ]);
  });

  test("decodes a failure naming the fact that could not be read and its kind", () => {
    const text = answer(
      [],
      [{ subject: folder, key: "git.branch", kind: "refused", message: "git: not a repository" }],
    );

    const inspection = decodeInspection(text);

    expect(inspection.failures).toEqual([
      {
        subject: { type: "folder", path: "/work" },
        key: "git.branch",
        kind: "refused",
        message: "git: not a repository",
      },
    ]);
  });

  test("decodes a failure about no one fact as its message alone", () => {
    const text = answer([], [{ kind: "unavailable", message: "saved facts: disk full" }]);

    const inspection = decodeInspection(text);

    expect(inspection.failures).toEqual([{ kind: "unavailable", message: "saved facts: disk full" }]);
  });

  test("decodes a failure without a kind, or with one it does not know, as of unknown kind", () => {
    const text = answer([], [{ message: "no kind" }, { kind: "melted", message: "strange kind" }]);

    const inspection = decodeInspection(text);

    expect(inspection.failures).toEqual([
      { kind: "unknown", message: "no kind" },
      { kind: "unknown", message: "strange kind" },
    ]);
  });

  test("refuses an answer of another version with one unreadable failure saying so", () => {
    const text = JSON.stringify({ version: 2, facts: [{ anything: true }], failures: [] });

    const inspection = decodeInspection(text);

    expect(inspection).toEqual({
      facts: [],
      failures: [{ kind: "unreadable", message: "pwe answered in version 2; only version 1 is read" }],
    });
  });

  test("refuses text that is not JSON with one failure saying so", () => {
    const inspection = decodeInspection("error: unexpected argument");

    expect(inspection.facts).toEqual([]);
    expect(inspection.failures).toHaveLength(1);
    expect(inspection.failures[0]!.message).toStartWith("pwe's answer is not JSON: ");
  });

  test("refuses JSON that is not an answer with one failure saying so", () => {
    const inspection = decodeInspection("null");

    expect(inspection.facts).toEqual([]);
    expect(inspection.failures).toHaveLength(1);
    expect(inspection.failures[0]!.message).toStartWith("pwe's answer is not readable: ");
  });
});
