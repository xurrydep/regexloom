import { describe, expect, it } from "vitest";
import { type MatchInfo, normalizeIpcError } from "@/lib/ipc/regex";
import { buildHighlightSegments } from "./lib/highlight";
import { useRegexTesterStore } from "./store";

function match(index: number, start: number, end: number, text: string): MatchInfo {
  return {
    index,
    span: { start, end, text },
    line: 1,
    column: 1,
    groups: [],
  };
}

describe("buildHighlightSegments", () => {
  it("splits input around matches using UTF-16 offsets", () => {
    const segments = buildHighlightSegments("a😀bc", [match(0, 3, 5, "bc")]);
    expect(segments).toEqual([
      { start: 0, end: 3, text: "a😀", matchIndex: null },
      { start: 3, end: 5, text: "bc", matchIndex: 0 },
    ]);
    expect(segments.map((segment) => segment.text).join("")).toBe("a😀bc");
  });

  it("clamps overlapping and out-of-range spans without duplicating text", () => {
    const input = "abcdef";
    const segments = buildHighlightSegments(input, [
      match(0, 1, 4, "bcd"),
      match(1, 3, 20, "def"),
      match(2, 50, 60, "ignored"),
    ]);
    expect(segments.map((segment) => segment.text).join("")).toBe(input);
    expect(segments).toEqual([
      { start: 0, end: 1, text: "a", matchIndex: null },
      { start: 1, end: 4, text: "bcd", matchIndex: 0 },
      { start: 4, end: 6, text: "ef", matchIndex: 1 },
    ]);
  });

  it("returns an empty list for empty input", () => {
    expect(buildHighlightSegments("", [match(0, 0, 0, "")])).toEqual([]);
  });
});

describe("normalizeIpcError", () => {
  it("preserves typed error fields from Rust", () => {
    expect(
      normalizeIpcError({
        code: "UNSUPPORTED_SYNTAX",
        message: "lookahead is not supported",
        feature: "lookahead",
        position: 3,
      }),
    ).toEqual({
      code: "UNSUPPORTED_SYNTAX",
      message: "lookahead is not supported",
      feature: "lookahead",
      position: 3,
    });
  });

  it("falls back to a generic error for unexpected values", () => {
    expect(normalizeIpcError("boom")).toEqual({ code: "IPC_ERROR", message: "boom" });
  });
});

describe("regex tester store", () => {
  it("toggles flags and clears editor state", () => {
    const store = useRegexTesterStore.getState();
    store.setPattern("abc");
    store.setInput("abc");
    store.toggleFlag("i");
    expect(useRegexTesterStore.getState().flags).toBe("i");
    store.toggleFlag("i");
    expect(useRegexTesterStore.getState().flags).toBe("");
    useRegexTesterStore.getState().clear();
    expect(useRegexTesterStore.getState().pattern).toBe("");
    expect(useRegexTesterStore.getState().input).toBe("");
  });
});
