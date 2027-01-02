interface LetterRow {
  readonly name: string;
  readonly right: number;
  readonly speed: number;
}

const NO_ROWS = { count: 0, rows: [] };

/** The made-up statistics of three tests with these letters. */
export const statisticsOf = (letters: readonly LetterRow[]) => ({
  tests: 3,
  now: { speed: 47, accuracy: 94, consistency: 72 },
  points: [],
  letters: { count: letters.length, rows: letters },
  combinations: NO_ROWS,
  words: NO_ROWS,
});
