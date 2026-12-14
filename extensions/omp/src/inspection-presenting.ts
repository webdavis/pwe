import type { Inspection, Subject } from "./inspection.ts";

export function presentInspection(inspection: Inspection): string[] {
  const lines: string[] = [];
  for (const fact of inspection.facts) {
    if (lines.length === 0) lines.push(subjectLine(fact.subject));
    lines.push(`  ${fact.key}  ${fact.value}`);
  }
  return lines;
}

function subjectLine(subject: Subject): string {
  return subject.type === "folder" ? `folder ${subject.path}` : "";
}
