import { describe, expect, it } from "vitest";
import { type ParseNode } from "@/lib/ipc/debugger";
import { type MatchInfo, type RegexTestResult } from "@/lib/ipc/regex";
import { buildMatchSteps } from "./lib/matchSteps";
import { flattenTree, formatPatternCaret } from "./lib/tree";

function node(id: number, children: ParseNode[] = []): ParseNode {
  return { id, kind: "sequence", label: `Node ${id}`, detail: "", start: 0, end: 1, children };
}

function match(index: number, start: number, end: number, text: string): MatchInfo {
  return {
    index,
    span: { start, end, text },
    line: 1,
    column: 1,
    groups: [
      { index: 1, name: "word", span: { start, end, text } },
      { index: 2, name: null, span: null },
    ],
  };
}

describe("flattenTree", () => {
  it("visits nodes in pre-order with depths", () => {
    const root = node(0, [node(1, [node(2)]), node(3)]);
    expect(flattenTree(root).map(({ node: item, depth }) => [item.id, depth])).toEqual([
      [0, 0],
      [1, 1],
      [2, 2],
      [3, 1],
    ]);
  });
});

describe("formatPatternCaret", () => {
  it("places the caret at the exact byte offset", () => {
    expect(formatPatternCaret("ab(?=c)", 2)).toEqual({
      before: "ab",
      marker: "^",
      after: "(?=c)",
    });
  });

  it("converts UTF-8 byte offsets to UTF-16 indices", () => {
    expect(formatPatternCaret("😀(?=a)", 4)).toEqual({
      before: "😀",
      marker: "^",
      after: "(?=a)",
    });
  });
});

describe("buildMatchSteps", () => {
  it("derives steps only from real match and capture spans", () => {
    const result: RegexTestResult = {
      engine: "rust-regex",
      matches: [match(0, 1, 4, "abc")],
      matchCount: 1,
      truncated: false,
      elapsedMs: 1,
      inputBytes: 5,
      inputChars: 5,
      lineCount: 1,
    };
    expect(buildMatchSteps(result)).toEqual([
      {
        key: "m-0",
        matchIndex: 0,
        kind: "match",
        label: "Match #0",
        start: 1,
        end: 4,
        text: "abc",
      },
      {
        key: "m-0-g-1",
        matchIndex: 0,
        kind: "group",
        label: "Group 1 (word)",
        start: 1,
        end: 4,
        text: "abc",
      },
    ]);
  });
});
