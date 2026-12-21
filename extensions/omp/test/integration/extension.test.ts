import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import extension from "../../src/index.ts";
import { ExtensionSpy } from "../helpers/extension-spy.ts";

describe("the omp extension", () => {
  let state: string;
  let stateHome: string | undefined;

  beforeEach(() => {
    state = mkdtempSync(join(tmpdir(), "pwe-omp-extension-"));
    stateHome = process.env.XDG_STATE_HOME;
    process.env.XDG_STATE_HOME = state;
  });

  afterEach(() => {
    if (stateHome === undefined) delete process.env.XDG_STATE_HOME;
    else process.env.XDG_STATE_HOME = stateHome;
    rmSync(state, { recursive: true });
  });

  test("journals what omp reports under the state folder", async () => {
    const omp = new ExtensionSpy();
    omp.printed = "Fri Dec 18 07:30:51 2026\n";
    extension(omp as never);

    await omp.emit("session_start");

    const journal = readFileSync(join(state, "pwe", "journal", "omp-01a2.jsonl"), "utf8");
    expect(JSON.parse(journal)).toMatchObject({ sequence: 1, harness: "omp", session: "01a2", event: "session_start" });
  }, 5000);

  test("journals under the home folder when the state home is not an absolute path", () => {
    const started = Bun.spawnSync([process.execPath, join(import.meta.dir, "..", "helpers", "start-extension.ts")], {
      cwd: state,
      env: { ...process.env, HOME: state, XDG_STATE_HOME: "relative-state-home" },
    });

    expect(started.exitCode).toBe(0);
    const journal = readFileSync(join(state, ".local", "state", "pwe", "journal", "omp-01a2.jsonl"), "utf8");
    expect(JSON.parse(journal)).toMatchObject({ session: "01a2", event: "session_start" });
  }, 5000);
});

describe("the omp extension's /pwe-env", () => {
  test("shows what pwe env list says", async () => {
    const omp = new ExtensionSpy();
    omp.printed = readFileSync(new URL("../../../../contract/environment-facts.json", import.meta.url), "utf8");
    extension(omp as never);

    await omp.run("pwe-env");

    expect(omp.ran).toEqual([["pwe", "env", "list", "--output", "json"]]);
    expect(omp.notified.join("\n")).toContain("git.branch");
  }, 5000);
});
