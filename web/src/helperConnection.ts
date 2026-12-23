export interface HelperSessionTarget {
  port: number;
  token: string;
  historyKey?: string;
}

export const HELPER_POLL_MS = 2500;
export const HELPER_PORT_START = 47821;
export const HELPER_PORT_END = 47830;
export const HELPER_SESSION_KEY = "rodtune.helper.session";

export const HELPER_MISSING_TITLE = "RodTune helper isn't running";
export const HELPER_MISSING_STATUS = "RodTune helper isn't running.";
export const HELPER_REPAIR_STATUS = "The helper rejected this tab's pairing token. Enter the 6-character code from the tray tooltip.";
export const HELPER_READY_STATUS = "RodTune helper is running. Enter the 6-character code from the tray tooltip.";

export class HelperNetworkError extends Error {
  constructor(message = HELPER_MISSING_STATUS) {
    super(message);
    this.name = "HelperNetworkError";
  }
}

export class HelperAuthError extends Error {
  readonly status = 401;

  constructor(message = HELPER_REPAIR_STATUS) {
    super(message);
    this.name = "HelperAuthError";
  }
}

export function helperPorts(preferred = HELPER_PORT_START): number[] {
  const ports = [preferred];
  for (let port = HELPER_PORT_START; port <= HELPER_PORT_END; port++) {
    if (port !== preferred) ports.push(port);
  }
  return ports;
}

export function isNetworkFailure(error: unknown): boolean {
  if (error instanceof HelperNetworkError) return true;
  if (!(error instanceof Error)) return false;
  if (error.name === "TypeError" || error.name === "HelperNetworkError") return true;
  return /networkerror|failed to fetch|load failed|network request failed|err_connection/i.test(error.message || "");
}

export function isUnauthorized(error: unknown): boolean {
  if (error instanceof HelperAuthError) return true;
  if (!(error instanceof Error)) return false;
  return error.name === "HelperAuthError" || /pairing token required/i.test(error.message || "");
}

export function isRawFetchError(text: string): boolean {
  return /networkerror when attempting to fetch resource|failed to fetch|load failed|network request failed/i.test(text);
}

export function friendlyHelperStatus(error: unknown, fallback: string): string {
  if (isUnauthorized(error)) return HELPER_REPAIR_STATUS;
  if (isNetworkFailure(error)) return HELPER_MISSING_STATUS;
  if (error instanceof Error && error.message && !isRawFetchError(error.message)) return error.message;
  return fallback;
}

export function displayStatus(status: string, connected: boolean): string {
  if (isRawFetchError(status)) {
    return connected ? "Could not reach the RodTune helper. Waiting to reconnect." : HELPER_MISSING_STATUS;
  }
  return status;
}

export type ReconnectChoice = "wait" | "pair" | "connect";

export function chooseReconnect(helperPort: number | null, token: string | null, rejectedTokens: Iterable<string> = []): ReconnectChoice {
  if (!helperPort) return "wait";
  if (!token) return "pair";
  const rejected = new Set(rejectedTokens);
  if (rejected.has(token)) return "pair";
  return "connect";
}

export function loadHelperSession(storage: Pick<Storage, "getItem"> | null | undefined): HelperSessionTarget | null {
  if (!storage) return null;
  try {
    const raw = storage.getItem(HELPER_SESSION_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as HelperSessionTarget;
    if (!parsed || typeof parsed.port !== "number" || typeof parsed.token !== "string" || !parsed.token) return null;
    return parsed;
  } catch {
    return null;
  }
}

export function saveHelperSession(storage: Pick<Storage, "setItem"> | null | undefined, target: HelperSessionTarget) {
  if (!storage) return;
  storage.setItem(HELPER_SESSION_KEY, JSON.stringify({ port: target.port, token: target.token, historyKey: target.historyKey }));
}

export function clearHelperSession(storage: Pick<Storage, "removeItem"> | null | undefined) {
  storage?.removeItem(HELPER_SESSION_KEY);
}
