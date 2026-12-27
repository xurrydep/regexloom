import { invoke } from "@tauri-apps/api/core";

export interface ParseRequest {
  pattern: string;
  flags: string;
}

export interface ParseNode {
  id: number;
  kind: string;
  label: string;
  detail: string;
  start: number;
  end: number;
  children: readonly ParseNode[];
}

export interface ParseResult {
  engine: string;
  pattern: string;
  flags: string;
  root: ParseNode;
  redosSafe: boolean;
  nodeCount: number;
}

export function parseRegex(request: ParseRequest): Promise<ParseResult> {
  return invoke<ParseResult>("regex_parse", { request });
}
