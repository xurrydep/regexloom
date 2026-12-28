import { create } from "zustand";
import { type IpcError, normalizeIpcError } from "@/lib/ipc/regex";
import {
  type LogEntry,
  type LogLevel,
  logFilter,
  logParseFile,
  logStats,
} from "@/lib/ipc/logs";

export type LevelFilter = "all" | LogLevel;

export interface LogAnalyzerState {
  path: string;
  filter: LevelFilter;
  pattern: string;
  entries: LogEntry[];
  counts: Record<string, number>;
  error: IpcError | null;
  running: boolean;
  setPath: (path: string) => void;
  setFilter: (filter: LevelFilter) => void;
  setPattern: (pattern: string) => void;
  load: () => Promise<void>;
  exportText: () => string;
}

export const useLogAnalyzerStore = create<LogAnalyzerState>()((set, get) => ({
  path: "",
  filter: "all",
  pattern: "",
  entries: [],
  counts: {},
  error: null,
  running: false,
  setPath: (path) => set({ path }),
  setFilter: (filter) => set({ filter }),
  setPattern: (pattern) => set({ pattern }),
  load: async () => {
    const { path, filter, pattern } = get();
    if (!path) {
      set({ error: { code: "VALIDATION", message: "Path required" }, entries: [] });
      return;
    }
    set({ running: true, error: null });
    try {
      const parsed = await logParseFile({ path });
      const filtered = await logFilter(
        parsed.entries,
        filter === "all"
          ? { pattern, caseInsensitive: true }
          : { pattern, caseInsensitive: true, levelFilter: filter },
      );
      const stats = await logStats(filtered);
      const counts: Record<string, number> = {};
      for (const [level, count] of stats.byLevel) {
        counts[level] = count;
      }
      set({ entries: filtered, counts, running: false });
    } catch (error: unknown) {
      set({ error: normalizeIpcError(error), running: false });
    }
  },
  exportText: () =>
    get()
      .entries.map((entry) => `${entry.timestamp} [${entry.level}] ${entry.message}`)
      .join("\n"),
}));
