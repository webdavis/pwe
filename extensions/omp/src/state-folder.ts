import { isAbsolute, join } from "node:path";

export function stateFolder(xdgStateHome: string | undefined, home: string | undefined): string | undefined {
  const state = xdgStateHome && isAbsolute(xdgStateHome) ? xdgStateHome : home && join(home, ".local", "state");
  return state ? join(state, "pwe") : undefined;
}
