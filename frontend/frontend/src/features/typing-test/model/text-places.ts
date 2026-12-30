import type { TextLine } from "./text-lines";

/** One letter of the text and where it stands. */
export interface LetterPlace {
  readonly letter: string;
  /** The index of its word in the test. */
  readonly word: number;
  /** Its place in the word; the space or the Enter after the word is the last one. */
  readonly position: number;
}

/** Every letter of a text in the order typed. */
export function textPlaces(lines: readonly TextLine[]): LetterPlace[] {
  return lines
    .flatMap(({ letters }) => {
      const words = letters.slice(0, -1).split(" ");
      return words.map((word, at) => word + (at === words.length - 1 ? letters.slice(-1) : " "));
    })
    .flatMap((letters, word) => Array.from(letters, (letter, position) => ({ letter, word, position })));
}
