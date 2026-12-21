type Handler = (event: never, ctx: never) => unknown;
type CommandHandler = (args: string, ctx: never) => Promise<void>;

export class OmpEventsSpy {
  sessionId = "01a2";
  cwd = "/work";
  agent = { kind: "main" as "main" | "sub", id: "Main", name: "main", depth: 0 };
  parentSession: string | undefined;
  readonly notified: { message: string; type?: string }[] = [];
  readonly handlers = new Map<string, Handler>();
  readonly commands = new Map<string, CommandHandler>();

  on = (event: string, handler: Handler): void => {
    this.handlers.set(event, handler);
  };

  registerCommand = (name: string, options: { handler: CommandHandler }): void => {
    this.commands.set(name, options.handler);
  };

  runCommand(name: string): Promise<void> | undefined {
    return this.commands.get(name)?.("", this.context() as never);
  }

  emit(event: string, payload: object = {}): unknown {
    return this.handlers.get(event)?.({ type: event, ...payload } as never, this.context() as never);
  }

  private context() {
    return {
      cwd: this.cwd,
      agent: this.agent,
      ui: { notify: (message: string, type?: string) => this.notified.push({ message, type }) },
      sessionManager: {
        getSessionId: () => this.sessionId,
        getHeader: () => ({ type: "session", id: this.sessionId, parentSession: this.parentSession }),
      },
    };
  }
}
