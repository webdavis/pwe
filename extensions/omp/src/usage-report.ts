export interface UsageLimit {
  window?: { id: string; durationMs: number; resetsAtMs?: number };
  tier?: string;
  usedFraction?: number;
}

export interface UsageAccount {
  provider: string;
  email?: string;
  plan?: string;
  inUse: boolean;
  limits: UsageLimit[];
}

export interface UsageReport {
  accounts: UsageAccount[];
}
