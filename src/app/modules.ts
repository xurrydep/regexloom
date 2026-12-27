import type { TranslationKey } from "@/lib/i18n";

export type ModuleKey =
  | "regex-tester"
  | "regex-debugger"
  | "text-diff"
  | "json-tools"
  | "xml-tools"
  | "log-analyzer"
  | "batch-replace"
  | "text-tools"
  | "pattern-library"
  | "history"
  | "settings";

export interface ModuleDescriptor {
  key: ModuleKey;
  labelKey: TranslationKey;
}

export const MODULES: readonly ModuleDescriptor[] = [
  { key: "regex-tester", labelKey: "regexTester" },
  { key: "regex-debugger", labelKey: "regexDebugger" },
  { key: "text-diff", labelKey: "textDiff" },
  { key: "json-tools", labelKey: "jsonTools" },
  { key: "xml-tools", labelKey: "xmlTools" },
  { key: "log-analyzer", labelKey: "logAnalyzer" },
  { key: "batch-replace", labelKey: "batchReplace" },
  { key: "text-tools", labelKey: "textTools" },
  { key: "pattern-library", labelKey: "patternLibrary" },
  { key: "history", labelKey: "history" },
  { key: "settings", labelKey: "settings" },
] as const;
