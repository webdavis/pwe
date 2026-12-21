import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import type { EnvironmentInspector } from "./environment-inspector.ts";
import { presentInspection } from "./inspection-presenting.ts";

export class PweEnvCommand {
  constructor(
    private readonly inspector: EnvironmentInspector,
    private readonly currentTime: () => number,
  ) {}

  register(omp: Pick<ExtensionAPI, "registerCommand">): void {
    omp.registerCommand("pwe-env", {
      description: "Show the facts pwe holds about this environment",
      handler: async (_args, ctx) => {
        ctx.ui.notify(presentInspection(await this.inspector.inspect(), this.currentTime()).join("\n"), "info");
      },
    });
  }
}
