import type { EnvironmentFact, FactValue, Inspection, InspectionFailure, Subject } from "./inspection.ts";

type Json = Record<string, unknown>;

export function decodeInspection(text: string): Inspection {
  const answer = JSON.parse(text) as Json;
  if (answer.version !== 1)
    return { facts: [], failures: [{ message: `pwe answered in version ${answer.version}; only version 1 is read` }] };
  return { facts: (answer.facts as Json[]).map(factOf), failures: (answer.failures as Json[]).map(failureOf) };
}

function factOf(fact: Json): EnvironmentFact {
  return {
    subject: subjectOf(fact.subject as Json),
    key: fact.key as string,
    value: fact.value as FactValue,
    observedMs: fact.observed_ms as number,
  };
}

function failureOf(failure: Json): InspectionFailure {
  if (failure.subject === undefined) return { message: failure.message as string };
  return {
    subject: subjectOf(failure.subject as Json),
    key: failure.key as string,
    message: failure.message as string,
  };
}

function subjectOf(subject: Json): Subject {
  if (subject.type === "session")
    return { type: "session", harness: subject.harness as string, session: subject.session as string };
  if (subject.type === "folder") return { type: "folder", path: subject.path as string };
  return { type: "unknown", name: String(subject.type) };
}
