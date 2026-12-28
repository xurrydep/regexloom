import { invoke } from "@tauri-apps/api/core";

export interface JsonFormatRequest {
  input: string;
  compact?: boolean;
}

export interface JsonFormatResult {
  output: string;
  isValid: boolean;
  error?: string;
}

export interface JsonMinifyRequest {
  input: string;
}

export interface JsonMinifyResult {
  output: string;
  charsSaved: number;
}

export interface JsonTreeRequest {
  input: string;
}

export interface JsonTreeNode {
  key: string;
  value: string;
  children: JsonTreeNode[];
  path: string;
  depth: number;
}

export interface JsonTreeResult {
  root: JsonTreeNode;
  totalNodes: number;
  maxDepth: number;
}

export interface JsonToCsvRequest {
  input: string;
  sep?: string;
}

export interface JsonToCsvResult {
  output: string;
  rows: number;
  cols: number;
}

export function jsonFormat(request: JsonFormatRequest): Promise<JsonFormatResult> {
  return invoke<JsonFormatResult>("json_format", { request });
}

export function jsonMinify(request: JsonMinifyRequest): Promise<JsonMinifyResult> {
  return invoke<JsonMinifyResult>("json_minify", { request });
}

export function jsonTree(request: JsonTreeRequest): Promise<JsonTreeResult> {
  return invoke<JsonTreeResult>("json_tree", { request });
}

export function jsonToCsv(request: JsonToCsvRequest): Promise<JsonToCsvResult> {
  return invoke<JsonToCsvResult>("json_to_csv", { request });
}
