import type { FactValue, Inspection, Subject } from "./inspection.ts";

export function presentInspection(inspection: Inspection): string[] {
  const groups = new Map<string, string[]>();
  for (const fact of inspection.facts) {
    const heading = subjectLine(fact.subject);
    groups.set(heading, [...(groups.get(heading) ?? []), `  ${fact.key}  ${valueText(fact.value)}`]);
  }
  return [...groups].flatMap(([heading, lines]) => [heading, ...lines]);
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
  if (subject.type === "folder") return `folder ${subject.path}`;
  return `unknown subject type ${subject.name}`;
}
