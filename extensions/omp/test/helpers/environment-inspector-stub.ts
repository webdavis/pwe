import type { EnvironmentInspector } from "../../src/environment-inspector.ts";
import type { Inspection } from "../../src/inspection.ts";

export class EnvironmentInspectorStub implements EnvironmentInspector {
  inspection: Inspection = { facts: [], failures: [] };

  async inspect(): Promise<Inspection> {
    return this.inspection;
  }
}
