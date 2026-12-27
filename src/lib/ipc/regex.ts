import { invoke } from "@tauri-apps/api/core";

export interface EngineCapabilities {
  id: string;
  name: string;
  lookaround: boolean;
  backreferences: boolean;
  atomicGroups: boolean;
  conditional: boolean;
  unicode: boolean;
  redosSafe: boolean;
  maxPatternLen: number;
  maxInputBytes: number;
  timeoutMs: number;
  supportedFlags: readonly string[];
}

export interface RegexTestRequest {
  pattern: string;
  flags: string;
  input: string;
  maxMatches?: number | null;
}

export interface Span {
  start: number;
  end: number;
  text: string;
}

export interface GroupCapture {
  index: number;
  name: string | null;
  span: Span | null;
}

export interface MatchInfo {
  index: number;
  span: Span;
  line: number;
  column: number;
  groups: readonly GroupCapture[];
}

export interface RegexTestResult {
  engine: string;
  matches: readonly MatchInfo[];
  matchCount: number;
  truncated: boolean;
  elapsedMs: number;
  inputBytes: number;
  inputChars: number;
  lineCount: number;
}

export interface IpcError {
  code: string;
  message: string;
  feature?: string;
  position?: number;
}

export function normalizeIpcError(error: unknown): IpcError {
  if (typeof error === "object" && error !== null && "code" in error && "message" in error) {
    const candidate = error as {
      code: unknown;
      message: unknown;
      feature?: unknown;
      position?: unknown;
    };
    return {
      code: String(candidate.code),
      message: String(candidate.message),
      feature: typeof candidate.feature === "string" ? candidate.feature : undefined,
      position: typeof candidate.position === "number" ? candidate.position : undefined,
    };
  }
  return { code: "IPC_ERROR", message: String(error) };
}

export function getRegexCapabilities(): Promise<EngineCapabilities> {
  return invoke<EngineCapabilities>("regex_capabilities");
}

export function testRegex(request: RegexTestRequest): Promise<RegexTestResult> {
  return invoke<RegexTestResult>("regex_test", { request });
}
