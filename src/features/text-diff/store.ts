import { create } from "zustand";
import { type IpcError, normalizeIpcError } from "@/lib/ipc/regex";
import { type DiffGranularity, type DiffResult, textDiff } from "@/lib/ipc/text";

export interface TextDiffState {
  left: string;
  right: string;
  granularity: DiffGranularity;
  ignoreWhitespace: boolean;
  ignoreCase: boolean;
  showUnified: boolean;
  result: DiffResult | null;
  error: IpcError | null;
  running: boolean;
  setLeft: (text: string) => void;
  setRight: (text: string) => void;
  setGranularity: (value: DiffGranularity) => void;
  setIgnoreWhitespace: (value: boolean) => void;
  setIgnoreCase: (value: boolean) => void;
  setShowUnified: (value: boolean) => void;
  run: () => Promise<void>;
}

export const useTextDiffStore = create<TextDiffState>()((set, get) => ({
  left: "",
  right: "",
  granularity: "line",
  ignoreWhitespace: false,
  ignoreCase: false,
  showUnified: false,
  result: null,
  error: null,
  running: false,
  setLeft: (left) => set({ left }),
  setRight: (right) => set({ right }),
  setGranularity: (granularity) => set({ granularity }),
  setIgnoreWhitespace: (ignoreWhitespace) => set({ ignoreWhitespace }),
  setIgnoreCase: (ignoreCase) => set({ ignoreCase }),
  setShowUnified: (showUnified) => set({ showUnified }),
  run: async () => {
    const { left, right, granularity, ignoreWhitespace, ignoreCase } = get();
    set({ running: true, error: null });
    try {
      const result = await textDiff({
        left,
        right,
        granularity,
        ignoreWhitespace,
        ignoreCase,
      });
      set({ result, running: false });
    } catch (error: unknown) {
      set({ result: null, error: normalizeIpcError(error), running: false });
    }
  },
}));
