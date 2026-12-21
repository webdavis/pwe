type Handler = (event: never, ctx: never) => unknown;

export class ExtensionSpy {
  readonly handlers = new Map<string, Handler[]>();

  on = (event: string, handler: Handler): void => {
    this.handlers.set(event, [...(this.handlers.get(event) ?? []), handler]);
  };

  emit(event: string, payload: object = {}): void {
    for (const handler of this.handlers.get(event) ?? [])
      handler({ type: event, ...payload } as never, context() as never);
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
