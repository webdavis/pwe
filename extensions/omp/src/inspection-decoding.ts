import type { EnvironmentFact, FactValue, FailureKind, Inspection, InspectionFailure, Subject } from "./inspection.ts";

type Json = Record<string, unknown>;

const kinds: FailureKind[] = ["unavailable", "refused", "unreadable", "lost", "unsaved"];

export function decodeInspection(text: string): Inspection {
  let answer: Json;
  try {
    answer = JSON.parse(text) as Json;
  } catch (error) {
    return unreadable(`pwe's answer is not JSON: ${(error as Error).message}`);
  }
  try {
    if (answer.version !== 1) return unreadable(`pwe answered in version ${answer.version}; only version 1 is read`);
    return { facts: (answer.facts as Json[]).map(factOf), failures: (answer.failures as Json[]).map(failureOf) };
  } catch (error) {
    return unreadable(`pwe's answer is not readable: ${(error as Error).message}`);
  }
}

function unreadable(message: string): Inspection {
  return { facts: [], failures: [{ kind: "unreadable", message }] };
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
  const kind = kinds.includes(failure.kind as FailureKind) ? (failure.kind as FailureKind) : "unknown";
  if (failure.subject === undefined) return { kind, message: failure.message as string };
  return {
    subject: subjectOf(failure.subject as Json),
    key: failure.key as string,
    kind,
    message: failure.message as string,
  };
}

function subjectOf(subject: Json): Subject {
  if (subject.type === "session")
    return { type: "session", harness: subject.harness as string, session: subject.session as string };
  if (subject.type === "machine") return { type: "machine" };
  if (subject.type === "account")
    return { type: "account", provider: subject.provider as string, account: subject.account as string };
  if (subject.type === "folder") return { type: "folder", path: subject.path as string };
  if (subject.type === "pull_request")
    return { type: "pull_request", repository: subject.repository as string, number: subject.number as number };
  return { type: "unknown", name: String(subject.type), raw: JSON.stringify(subject) };
}
