import { create } from "zustand";
import { type IpcError, normalizeIpcError } from "@/lib/ipc/regex";
import { type TextAction, type TextStats, textProcess } from "@/lib/ipc/text";

export interface TextToolsState {
  input: string;
  output: string;
  action: TextAction;
  stats: TextStats;
  error: IpcError | null;
  running: boolean;
  setInput: (text: string) => void;
  setAction: (action: TextAction) => void;
  run: () => Promise<void>;
}

const EMPTY_STATS: TextStats = { bytes: 0, chars: 0, words: 0, lines: 0, whitespace: 0 };

export const useTextToolsStore = create<TextToolsState>()((set, get) => ({
  input: "",
  output: "",
  action: "base64Encode",
  stats: EMPTY_STATS,
  error: null,
  running: false,
  setInput: (input) => set({ input }),
  setAction: (action) => set({ action }),
  run: async () => {
    const { action, input } = get();
    set({ running: true, error: null });
    try {
      const result = await textProcess({ action, input });
      set({ output: result.output, stats: result.stats, running: false });
    } catch (error: unknown) {
      set({ error: normalizeIpcError(error), running: false });
    }
  },
}));
