import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { stateFolder } from "../../../src/state-folder.ts";

type Case = { xdg_state_home: string | null; home: string | null; state_folder: string | null };

const cases = JSON.parse(
  readFileSync(new URL("../../../../../contract/state-folder.json", import.meta.url), "utf8"),
) as Case[];

describe("the pinned state folder contract", () => {
  test("pwe's state folder follows every case pwe itself follows", () => {
    const found = cases.map((c) => ({
      ...c,
      state_folder: stateFolder(c.xdg_state_home ?? undefined, c.home ?? undefined) ?? null,
    }));

    expect(found).toEqual(cases);
  });
});
