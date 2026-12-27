import { create } from "zustand";
import type { BuiltinPattern, SavedPattern } from "@/lib/ipc/library";
import type { IpcError } from "@/lib/ipc/regex";

export interface PatternLibraryState {
  builtins: readonly BuiltinPattern[];
  saved: readonly SavedPattern[];
  query: string;
  category: string;
  selectedKey: string | null;
  error: IpcError | null;
  loading: boolean;
  setBuiltins: (builtins: readonly BuiltinPattern[]) => void;
  setSaved: (saved: readonly SavedPattern[]) => void;
  setQuery: (query: string) => void;
  setCategory: (category: string) => void;
  setSelectedKey: (key: string | null) => void;
  setError: (error: IpcError | null) => void;
  setLoading: (loading: boolean) => void;
}

export const usePatternLibraryStore = create<PatternLibraryState>()((set) => ({
  builtins: [],
  saved: [],
  query: "",
  category: "all",
  selectedKey: null,
  error: null,
  loading: false,
  setBuiltins: (builtins) => set({ builtins }),
  setSaved: (saved) => set({ saved }),
  setQuery: (query) => set({ query }),
  setCategory: (category) => set({ category }),
  setSelectedKey: (selectedKey) => set({ selectedKey }),
  setError: (error) => set({ error }),
  setLoading: (loading) => set({ loading }),
}));
