import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import type { RexSessionStart } from "./rex-session-start.ts";

export class OmpRexSessionStartObserver {
  constructor(private readonly sessionStart: RexSessionStart) {}

  observe(omp: Pick<ExtensionAPI, "on">): void {
    omp.on("before_agent_start", async (event, ctx) => {
      if (ctx.agent.kind !== "main") return;
      const answer = await this.sessionStart.text();
      if (answer.kind === "text" && answer.text) return { systemPrompt: [...event.systemPrompt, answer.text] };
    });
  }
}
