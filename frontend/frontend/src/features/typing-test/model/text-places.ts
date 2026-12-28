/** One letter of the text and where it stands. */
export interface LetterPlace {
  readonly letter: string;
  /** The index of its word in the test. */
  readonly word: number;
  /** Its place in the word; the space after the word is the last one. */
  readonly position: number;
}

/** Every letter of a text in the order typed. */
export function textPlaces(words: readonly string[]): LetterPlace[] {
  return words.flatMap((word, at) => Array.from(`${word} `, (letter, position) => ({ letter, word: at, position })));
}
