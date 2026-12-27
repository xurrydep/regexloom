import { invoke } from "@tauri-apps/api/core";

export interface BuiltinPattern {
  id: string;
  name: string;
  category: string;
  pattern: string;
  flags: string;
  sampleText: string;
  description: string;
  engine: string;
}

export interface SavedPattern {
  id: number;
  name: string;
  category: string;
  pattern: string;
  flags: string;
  sampleText: string;
  engine: string;
  description: string;
  createdAt: string;
  updatedAt: string;
}

export interface SavePatternRequest {
  name: string;
  category: string;
  pattern: string;
  flags: string;
  sampleText: string;
  description: string;
}

export function listBuiltinPatterns(): Promise<BuiltinPattern[]> {
  return invoke<BuiltinPattern[]>("list_builtin_patterns");
}

export function listSavedPatterns(): Promise<SavedPattern[]> {
  return invoke<SavedPattern[]>("list_saved_patterns");
}

export function savePattern(request: SavePatternRequest): Promise<SavedPattern> {
  return invoke<SavedPattern>("save_pattern", { request });
}

export function deletePattern(id: number): Promise<void> {
  return invoke<void>("delete_pattern", { id });
}
