import type { EnvironmentFact, FactValue, Inspection, Subject } from "./inspection.ts";

type Json = Record<string, unknown>;

export function decodeInspection(text: string): Inspection {
  const answer = JSON.parse(text) as Json;
  return { facts: (answer.facts as Json[]).map(factOf), failures: [] };
}

function factOf(fact: Json): EnvironmentFact {
  return {
    subject: subjectOf(fact.subject as Json),
    key: fact.key as string,
    value: fact.value as FactValue,
    observedMs: fact.observed_ms as number,
  };
}

function subjectOf(subject: Json): Subject {
  if (subject.type === "session")
    return { type: "session", harness: subject.harness as string, session: subject.session as string };
  if (subject.type === "folder") return { type: "folder", path: subject.path as string };
  return { type: "unknown", name: String(subject.type) };
}
