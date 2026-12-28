const LINE_LENGTH = 44;
const SHOWN_LINES = 3;

export interface TextLine {
  /** The place of its first letter in the text. */
  readonly start: number;
  /** The letters, the space after the last word too. */
  readonly letters: string;
}

function splitLines(text: string): TextLine[] {
  const lines: TextLine[] = [];
  let start = 0;
  let letters = "";
  for (const word of text.split(" ")) {
    if (letters !== "" && letters.length + word.length > LINE_LENGTH) {
      lines.push({ start, letters });
      start += letters.length;
      letters = "";
    }
    letters += `${word} `;
  }
  return [...lines, { start, letters }];
}

/** The few lines around the cursor: its own one in the middle, except at both ends of the text. */
export function visibleLines(text: string, cursor: number): TextLine[] {
  const lines = splitLines(text);
  const current = lines.findLastIndex(({ start }) => start <= cursor);
  const first = Math.max(0, Math.min(current - 1, lines.length - SHOWN_LINES));
  return lines.slice(first, first + SHOWN_LINES);
}
