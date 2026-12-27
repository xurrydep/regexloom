import { create } from "zustand";
import type { ParseResult } from "@/lib/ipc/debugger";
import type { IpcError, RegexTestResult } from "@/lib/ipc/regex";

export interface RegexDebuggerState {
  pattern: string;
  flags: string;
  input: string;
  parseResult: ParseResult | null;
  parseError: IpcError | null;
  testResult: RegexTestResult | null;
  running: boolean;
  setPattern: (pattern: string) => void;
  setFlags: (flags: string) => void;
  setInput: (input: string) => void;
  loadFromTester: (pattern: string, flags: string, input: string) => void;
  setParseResult: (parseResult: ParseResult | null) => void;
  setParseError: (parseError: IpcError | null) => void;
  setTestResult: (testResult: RegexTestResult | null) => void;
  setRunning: (running: boolean) => void;
}

export const useRegexDebuggerStore = create<RegexDebuggerState>()((set) => ({
  pattern: "",
  flags: "",
  input: "",
  parseResult: null,
  parseError: null,
  testResult: null,
  running: false,
  setPattern: (pattern) => set({ pattern }),
  setFlags: (flags) => set({ flags }),
  setInput: (input) => set({ input }),
  loadFromTester: (pattern, flags, input) =>
    set({ pattern, flags, input, parseResult: null, parseError: null, testResult: null }),
  setParseResult: (parseResult) => set({ parseResult }),
  setParseError: (parseError) => set({ parseError }),
  setTestResult: (testResult) => set({ testResult }),
  setRunning: (running) => set({ running }),
}));
