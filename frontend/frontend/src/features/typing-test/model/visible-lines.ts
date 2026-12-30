import type { TextLine } from "./text-lines";

const SHOWN_LINES = 3;

/** The few lines around the cursor: its own one in the middle, except at both ends of the text. */
export function visibleLines(lines: readonly TextLine[], cursor: number): readonly TextLine[] {
  const current = lines.findLastIndex(({ start }) => start <= cursor);
  const first = Math.max(0, Math.min(current - 1, lines.length - SHOWN_LINES));
  return lines.slice(first, first + SHOWN_LINES);
}
