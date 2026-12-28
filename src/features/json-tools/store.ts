import { create } from "zustand";
import { type JsonTreeResult, jsonFormat, jsonMinify, jsonToCsv, jsonTree } from "@/lib/ipc/json";
import { type IpcError, normalizeIpcError } from "@/lib/ipc/regex";

export type JsonAction = "format" | "minify" | "tree" | "toCsv";

export interface JsonToolsState {
  input: string;
  output: string;
  action: JsonAction;
  tree: JsonTreeResult | null;
  meta: string;
  error: IpcError | null;
  running: boolean;
  setInput: (text: string) => void;
  setAction: (action: JsonAction) => void;
  run: () => Promise<void>;
}

const treeToString = (node: JsonTreeResult["root"], depth = 0): string => {
  const indent = "  ".repeat(depth);
  const line = `${indent}${node.key}: ${node.value}`;
  const children = node.children.map((child) => treeToString(child, depth + 1));
  return [line, ...children].join("\n");
};

export const useJsonToolsStore = create<JsonToolsState>()((set, get) => ({
  input: "",
  output: "",
  action: "format",
  tree: null,
  meta: "",
  error: null,
  running: false,
  setInput: (input) => set({ input }),
  setAction: (action) => set({ action }),
  run: async () => {
    const { input, action } = get();
    set({ running: true, error: null });
    try {
      switch (action) {
        case "format": {
          const result = await jsonFormat({ input });
          set({
            output: result.isValid ? result.output : (result.error ?? "Invalid JSON"),
            meta: "",
            tree: null,
            running: false,
          });
          return;
        }
        case "minify": {
          const result = await jsonMinify({ input });
          set({
            output: result.output,
            meta: String(result.charsSaved),
            tree: null,
            running: false,
          });
          return;
        }
        case "tree": {
          const result = await jsonTree({ input });
          set({
            output: treeToString(result.root),
            meta: `${result.totalNodes}/${result.maxDepth}`,
            tree: result,
            running: false,
          });
          return;
        }
        case "toCsv": {
          const result = await jsonToCsv({ input });
          set({
            output: result.output,
            meta: `${result.rows}/${result.cols}`,
            tree: null,
            running: false,
          });
          return;
        }
      }
    } catch (error: unknown) {
      set({ error: normalizeIpcError(error), running: false });
    }
  },
}));
