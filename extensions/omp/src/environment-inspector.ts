import type { Inspection } from "./inspection.ts";

export interface EnvironmentInspector {
  inspect(): Promise<Inspection>;
}
