import type { ParseNode } from "@/lib/ipc/debugger";

export interface FlatNode {
  node: ParseNode;
  depth: number;
}

export function flattenTree(root: ParseNode): FlatNode[] {
  const result: FlatNode[] = [];
  const visit = (node: ParseNode, depth: number) => {
    result.push({ node, depth });
    for (const child of node.children) {
      visit(child, depth + 1);
    }
  };
  visit(root, 0);
  return result;
}

export interface CaretDisplay {
  before: string;
  marker: string;
  after: string;
}

/** Renders a byte offset inside a pattern as a caret line for parse errors. */
export function formatPatternCaret(pattern: string, bytePosition: number): CaretDisplay {
  const bytes = new TextEncoder().encode(pattern);
  const clamped = Math.max(0, Math.min(bytePosition, bytes.length));
  const charIndex = new TextDecoder().decode(bytes.slice(0, clamped)).length;
  return {
    before: pattern.slice(0, charIndex),
    marker: "^",
    after: pattern.slice(charIndex),
  };
}
