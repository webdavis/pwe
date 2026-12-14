import type { Inspection, Subject } from "./inspection.ts";

export function presentInspection(inspection: Inspection): string[] {
  const groups = new Map<string, string[]>();
  for (const fact of inspection.facts) {
    const heading = subjectLine(fact.subject);
    groups.set(heading, [...(groups.get(heading) ?? []), `  ${fact.key}  ${fact.value}`]);
  }
  return [...groups].flatMap(([heading, lines]) => [heading, ...lines]);
}

function subjectLine(subject: Subject): string {
  if (subject.type === "session") return `session ${subject.harness} ${subject.session}`;
  return subject.type === "folder" ? `folder ${subject.path}` : "";
}
