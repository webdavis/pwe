import type { FactValue, Inspection, InspectionFailure, Subject } from "./inspection.ts";

export function presentInspection(inspection: Inspection): string[] {
  const failed = new Set(inspection.failures.flatMap((f) => ("subject" in f ? [factName(f.subject, f.key)] : [])));
  const groups = new Map<string, string[]>();
  for (const fact of inspection.facts) {
    const heading = subjectLine(fact.subject);
    const lines = groups.get(heading) ?? groups.set(heading, []).get(heading)!;
    const remembered = failed.has(factName(fact.subject, fact.key)) ? "  (remembered)" : "";
    lines.push(`  ${fact.key}  ${valueText(fact.value)}${remembered}`);
  }
  return [...[...groups].flatMap(([heading, lines]) => [heading, ...lines]), ...inspection.failures.map(failureLine)];
}

function factName(subject: Subject, key: string): string {
  return `${subjectLine(subject)} ${key}`;
}

function failureLine(failure: InspectionFailure): string {
  const named = "subject" in failure ? `${factName(failure.subject, failure.key)}: ` : "";
  return `failed: ${named}${failure.message.trim()}`;
}

function valueText(value: FactValue): string {
  return typeof value === "object" ? pieces(value, "").join(" ") : String(value);
}

function pieces(value: FactValue, path: string): string[] {
  if (typeof value !== "object") return [`${path}=${value}`];
  return Object.entries(value).flatMap(([name, piece]) => pieces(piece, path ? `${path}.${name}` : name));
}

function subjectLine(subject: Subject): string {
  if (subject.type === "session") return `session ${subject.harness} ${subject.session}`;
  if (subject.type === "machine") return "machine";
  if (subject.type === "account") return `account ${subject.provider} ${subject.account}`;
  if (subject.type === "folder") return `folder ${subject.path}`;
  if (subject.type === "pull_request") return `pull request ${subject.repository}#${subject.number}`;
  return `unknown subject type ${subject.name} ${subject.raw}`;
}
