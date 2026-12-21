type Handler = (event: never, ctx: never) => unknown;
type CommandHandler = (args: string, ctx: never) => Promise<void>;

export class ExtensionSpy {
  readonly handlers = new Map<string, Handler[]>();
  readonly commands = new Map<string, CommandHandler>();
  readonly ran: string[][] = [];
  readonly notified: string[] = [];
  printed = "";

  on = (event: string, handler: Handler): void => {
    this.handlers.set(event, [...(this.handlers.get(event) ?? []), handler]);
  };

  registerCommand = (name: string, options: { handler: CommandHandler }): void => {
    this.commands.set(name, options.handler);
  };

  exec = async (command: string, args: string[]) => {
    this.ran.push([command, ...args]);
    return { stdout: this.printed, stderr: "", code: 0 };
  };

  async emit(event: string, payload: object = {}): Promise<void> {
    for (const handler of this.handlers.get(event) ?? [])
      await handler({ type: event, ...payload } as never, context() as never);
  }

  async run(command: string): Promise<void> {
    const ui = { notify: (message: string) => this.notified.push(message) };
    await this.commands.get(command)?.("", { ...context(), ui } as never);
  }
}

function context() {
  return {
    cwd: "/work",
    agent: { kind: "main", id: "Main", name: "main", depth: 0 },
    sessionManager: {
      getSessionId: () => "01a2",
      getHeader: () => ({ type: "session", id: "01a2" }),
    },
  };
}
