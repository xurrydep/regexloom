import { invoke } from "@tauri-apps/api/core";

export type DiffGranularity = "line" | "word" | "char";

export interface DiffRequest {
  left: string;
  right: string;
  granularity?: DiffGranularity;
  ignoreWhitespace?: boolean;
  ignoreCase?: boolean;
}

export type DiffRowKind = "equal" | "insert" | "delete" | "replace";

export interface DiffRow {
  kind: DiffRowKind;
  leftLine?: number;
  rightLine?: number;
  leftText: string;
  rightText: string;
}

export interface DiffResult {
  rows: DiffRow[];
  added: number;
  removed: number;
  unchanged: number;
  truncated: boolean;
  unified: string;
}

export type TextAction =
  | "base64Encode"
  | "base64Decode"
  | "urlEncode"
  | "urlDecode"
  | "htmlEncode"
  | "htmlDecode"
  | "sha256"
  | "upperCase"
  | "lowerCase"
  | "trimLines"
  | "collapseWhitespace"
  | "removeEmptyLines"
  | "sortLinesAsc"
  | "sortLinesDesc"
  | "dedupeLines"
  | "toLf"
  | "toCrLf";

export interface TextStats {
  bytes: number;
  chars: number;
  words: number;
  lines: number;
  whitespace: number;
}

export interface TextProcessResult {
  output: string;
  stats: TextStats;
}

export function textDiff(request: DiffRequest): Promise<DiffResult> {
  return invoke<DiffResult>("text_diff", { request });
}

export function textProcess(request: {
  action: TextAction;
  input: string;
}): Promise<TextProcessResult> {
  return invoke<TextProcessResult>("text_process", { request });
}
