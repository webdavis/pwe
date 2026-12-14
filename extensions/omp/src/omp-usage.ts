export interface OmpUsageLimit {
  scope: { provider?: string; tier?: string };
  window?: { id: string; durationMs?: number; resetsAt?: number };
  amount: { usedFraction?: number };
}

export interface OmpUsageReport {
  provider: string;
  limits: OmpUsageLimit[];
  metadata?: Record<string, unknown>;
}

export interface OmpUsageContext {
  model: { provider: string } | undefined;
  sessionManager: { getSessionId(): string };
  modelRegistry: {
    getProviderBaseUrl?(provider: string): string | undefined;
    authStorage: {
      usage: {
        reports(options: {
          baseUrlResolver: (provider: string) => string | undefined;
        }): Promise<OmpUsageReport[] | null>;
      };
      oauth: { accounts(provider: string, sessionId?: string): { credentialId: number; active: boolean }[] };
    };
  };
}
