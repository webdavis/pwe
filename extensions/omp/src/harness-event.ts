export interface UsageEventWindow {
  id: string;
  tier?: string;
  used_percent: number;
  duration_ms?: number;
  resets_at_ms?: number;
}

export interface HarnessProcess {
  pid: number;
  started: string;
}

export type HarnessEvent =
  | { session: string; event: "agent_start" | "session_shutdown" }
  | { session: string; event: "agent_end"; outcome: "done" | "aborted" }
  | { session: string; event: "agent_end"; outcome: "error"; error: string }
  | {
      session: string;
      event: "session_start";
      folder: string;
      process?: HarnessProcess;
      agent?: string;
      parent?: string;
    }
  | { session: string; event: "tool_execution_start"; call: string; tool: string; command?: string }
  | { session: string; event: "tool_execution_end"; call: string; tool: string; failed: boolean }
  | { session: string; event: "report_failed"; failed_event: string; error: string }
  | {
      session: string;
      event: "user_wait_start" | "user_wait_end";
      reason: "approval" | "question";
      call: string;
      tool: string;
    }
  | { session: string; event: "user_wait_start" | "user_wait_end"; reason: "plan_review" }
  | {
      session: string;
      event: "usage";
      provider: string;
      account: string;
      plan?: string;
      in_use: boolean;
      windows: UsageEventWindow[];
    };
