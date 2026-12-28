import { invoke } from "@tauri-apps/api/core";

export type LogLevel = "debug" | "info" | "warning" | "error" | "critical";

export interface LogEntry {
  timestamp: string;
  level: LogLevel;
  message: string;
  source?: string;
  tags?: string[];
}

export interface LogFileRequest {
  path: string;
  since?: string;
}

export interface LogFileResult {
  entries: LogEntry[];
  truncated: boolean;
  totalLines: number;
}

export interface LogFilterRequest {
  pattern: string;
  caseInsensitive?: boolean;
  levelFilter?: LogLevel;
}

export interface LogStats {
  totalEntries: number;
  byLevel: [string, number][];
  earliest?: string;
  latest?: string;
}

export function logParseFile(request: LogFileRequest): Promise<LogFileResult> {
  return invoke<LogFileResult>("log_parse_file", { request });
}

export function logFilter(
  entries: LogEntry[],
  request: LogFilterRequest,
): Promise<LogEntry[]> {
  return invoke<LogEntry[]>("log_filter", { entries, request });
}

export function logStats(entries: LogEntry[]): Promise<LogStats> {
  return invoke<LogStats>("log_stats", { entries });
}
