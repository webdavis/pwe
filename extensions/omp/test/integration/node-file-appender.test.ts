import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { NodeFileAppender } from "../../src/node-file-appender.ts";

describe("NodeFileAppender", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "pwe-omp-"));
  });

  afterEach(() => {
    rmSync(root, { recursive: true });
  });

  test("creates the missing folder and appends after what is there", () => {
    const path = join(root, "pwe", "journal", "omp-01a2.jsonl");
    const appender = new NodeFileAppender();

    appender.append(path, "one\n");
    appender.append(path, "two\n");

    expect(readFileSync(path, "utf8")).toBe("one\ntwo\n");
  });
});
