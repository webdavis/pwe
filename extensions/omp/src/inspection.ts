export type FactValue = string | number | { [name: string]: FactValue };

export type Subject =
  | { type: "machine" }
  | { type: "account"; provider: string; account: string }
  | { type: "folder"; path: string }
  | { type: "session"; harness: string; session: string }
  | { type: "pull_request"; repository: string; number: number }
  | { type: "unknown"; name: string; raw: string };

export interface EnvironmentFact {
  subject: Subject;
  key: string;
  value: FactValue;
  observedMs: number;
}

export interface InspectionFailure {
  message: string;
}

export interface Inspection {
  facts: EnvironmentFact[];
  failures: InspectionFailure[];
}
