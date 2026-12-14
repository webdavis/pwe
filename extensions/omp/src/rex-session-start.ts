export type RexSessionStartAnswer = { kind: "text"; text: string } | { kind: "failure"; message: string };

export interface RexSessionStart {
  text(): Promise<RexSessionStartAnswer>;
}
