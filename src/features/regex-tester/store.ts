import { create } from "zustand";
import type { EngineCapabilities, IpcError, RegexTestResult } from "@/lib/ipc/regex";

export interface RegexTesterState {
  pattern: string;
  flags: string;
  input: string;
  capabilities: EngineCapabilities | null;
  result: RegexTestResult | null;
  error: IpcError | null;
  running: boolean;
  setPattern: (pattern: string) => void;
  setFlags: (flags: string) => void;
  setInput: (input: string) => void;
  toggleFlag: (flag: string) => void;
  setCapabilities: (capabilities: EngineCapabilities) => void;
  setResult: (result: RegexTestResult | null) => void;
  setError: (error: IpcError | null) => void;
  setRunning: (running: boolean) => void;
  clear: () => void;
}

export const useRegexTesterStore = create<RegexTesterState>()((set) => ({
  pattern: "",
  flags: "",
  input: "",
  capabilities: null,
  result: null,
  error: null,
  running: false,
  setPattern: (pattern) => set({ pattern }),
  setFlags: (flags) => set({ flags }),
  setInput: (input) => set({ input }),
  toggleFlag: (flag) =>
    set((state) => ({
      flags: state.flags.includes(flag)
        ? state.flags.replaceAll(flag, "")
        : `${state.flags}${flag}`,
    })),
  setCapabilities: (capabilities) => set({ capabilities }),
  setResult: (result) => set({ result }),
  setError: (error) => set({ error }),
  setRunning: (running) => set({ running }),
  clear: () => set({ pattern: "", flags: "", input: "", result: null, error: null }),
}));
