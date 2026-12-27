import type { MatchInfo } from "@/lib/ipc/regex";

export interface HighlightSegment {
  start: number;
  end: number;
  text: string;
  matchIndex: number | null;
}

/** Splits input into plain and highlighted segments using UTF-16 match spans. */
export function buildHighlightSegments(
  input: string,
  matches: readonly MatchInfo[],
): HighlightSegment[] {
  const segments: HighlightSegment[] = [];
  const length = input.length;
  let cursor = 0;

  for (const match of matches) {
    const start = Math.max(cursor, Math.min(match.span.start, length));
    const end = Math.max(start, Math.min(match.span.end, length));
    if (start > cursor) {
      segments.push({
        start: cursor,
        end: start,
        text: input.slice(cursor, start),
        matchIndex: null,
      });
    }
    if (end > start) {
      segments.push({ start, end, text: input.slice(start, end), matchIndex: match.index });
    }
    cursor = Math.max(cursor, end);
  }

  if (cursor < length) {
    segments.push({ start: cursor, end: length, text: input.slice(cursor), matchIndex: null });
  }
  return segments;
}
