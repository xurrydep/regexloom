import type { RegexTestResult } from "@/lib/ipc/regex";

export interface MatchStep {
  key: string;
  matchIndex: number;
  kind: "match" | "group";
  label: string;
  start: number;
  end: number;
  text: string;
}

/** Actual match and capture boundaries from a test run; no fabricated backtracking steps. */
export function buildMatchSteps(result: RegexTestResult): MatchStep[] {
  const steps: MatchStep[] = [];
  for (const match of result.matches) {
    steps.push({
      key: `m-${match.index}`,
      matchIndex: match.index,
      kind: "match",
      label: `Match #${match.index}`,
      start: match.span.start,
      end: match.span.end,
      text: match.span.text,
    });
    for (const group of match.groups) {
      if (!group.span) continue;
      steps.push({
        key: `m-${match.index}-g-${group.index}`,
        matchIndex: match.index,
        kind: "group",
        label: group.name
          ? `Group ${group.index} (${group.name})`
          : `Group ${group.index}`,
        start: group.span.start,
        end: group.span.end,
        text: group.span.text,
      });
    }
  }
  return steps;
}
