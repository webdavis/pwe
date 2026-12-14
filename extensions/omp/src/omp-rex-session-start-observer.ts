import type { ExtensionAPI } from "@oh-my-pi/pi-coding-agent";
import type { RexSessionStart, RexSessionStartAnswer } from "./rex-session-start.ts";

const NAME = "rex-session-start";

export class OmpRexSessionStartObserver {
  private warned = false;

  constructor(private readonly sessionStart: RexSessionStart) {}

  observe(omp: Pick<ExtensionAPI, "on" | "registerCommand">): void {
    omp.on("before_agent_start", async (event, ctx) => {
      if (ctx.agent.kind !== "main") return;
      const answer = await this.sessionStart.text();
      if (answer.kind === "text" && answer.text) return { systemPrompt: [...event.systemPrompt, answer.text] };
      if (answer.kind === "failure" && !this.warned) {
        this.warned = true;
        ctx.ui.notify(wordingOf(answer), "warning");
      }
    });
    omp.registerCommand(NAME, {
      description: "Show the session-start text Rex gave the agent",
      handler: async (_args, ctx) => ctx.ui.notify(wordingOf(await this.sessionStart.text()), "info"),
    });
  }
}

function wordingOf(answer: RexSessionStartAnswer): string {
  if (answer.kind === "failure") return `${NAME}: couldn't send Rex's session-start text: ${answer.message}`;
  if (!answer.text) return `${NAME}: Rex gave no session-start text, so nothing was sent`;
  return `${NAME}: sent Rex's session-start text:\n\n${answer.text}`;
}
