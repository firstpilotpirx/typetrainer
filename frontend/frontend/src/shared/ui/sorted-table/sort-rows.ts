/** What a column is sorted by. */
export type SortValue = string | number | undefined;

/** The column that orders the rows: the smallest first or, reversed, the largest; texts by the alphabet. */
export interface Sort {
  /** The name of the column. */
  readonly by: string;
  readonly isReversed: boolean;
}

/** The order after a click on a column. */
export function nextSort(sort: Sort | undefined, by: string): Sort {
  return { by, isReversed: sort?.by === by && !sort.isReversed };
}

function difference(a: SortValue, b: SortValue): number {
  return typeof a === "string" && typeof b === "string" ? a.localeCompare(b) : Number(a) - Number(b);
}

/** All rows in this order; those without a value stand last both ways. */
export function sortRows<Row>(
  rows: readonly Row[],
  valueOf: (row: Row) => SortValue,
  isReversed: boolean,
): readonly Row[] {
  return rows.toSorted((first, second) => {
    const a = valueOf(first);
    const b = valueOf(second);
    if (a === undefined || b === undefined) return Number(a === undefined) - Number(b === undefined);
    return difference(a, b) * (isReversed ? -1 : 1);
  });
}
