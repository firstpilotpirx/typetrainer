import { ENTER_SIGN } from "../../../shared/enter-sign";

const LINE_LENGTH = 44;

export interface TextLine {
  /** The place of its first letter in the text. */
  readonly start: number;
  /** The letters; the last one is the space after the last word, or Enter. */
  readonly letters: string;
}

const lineEnd = (enterAtLineEnd: boolean) => (enterAtLineEnd ? ENTER_SIGN : " ");

/** The lines the trainer made, each as it is. */
export function trainerLines(
  lines: readonly { readonly words: readonly string[] }[],
  enterAtLineEnd: boolean,
): TextLine[] {
  let start = 0;
  return lines.map(({ words }) => {
    const line = { start, letters: words.join(" ") + lineEnd(enterAtLineEnd) };
    start += line.letters.length;
    return line;
  });
}

/** Cuts a text at its spaces into lines; `enterAtLineEnd` when a line ends with Enter instead of the space. */
export function textLines(words: readonly string[], enterAtLineEnd: boolean): TextLine[] {
  const lines: TextLine[] = [];
  let start = 0;
  let letters = "";
  const endLine = () => {
    lines.push({ start, letters: letters.slice(0, -1) + lineEnd(enterAtLineEnd) });
    start += letters.length;
    letters = "";
  };
  for (const word of words) {
    if (letters !== "" && letters.length + word.length > LINE_LENGTH) endLine();
    letters += `${word} `;
  }
  endLine();
  return lines;
}
