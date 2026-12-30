import type { SpotRowResponse, SpotTableResponse } from "../../../shared/api";

const FIRST_ROWS = 8;
const MOST_ROWS = 200;
/** A smaller share of right ones than this many percent, as shown, is weak. */
const WEAK = 90;

/** The lengths of a combination to choose from. */
export const LENGTHS = [
  ["", "All"],
  ["2", "2"],
  ["3", "3"],
  ["4", "4"],
  ["5", "5"],
] as const;

/** The column that orders the rows: the worst first or, reversed, the best; names by the alphabet. */
export interface Sort {
  readonly by: keyof SpotRowResponse;
  readonly isReversed: boolean;
}

/** The order the trainer gives. */
export const ACCURACY_FIRST: Sort = { by: "right", isReversed: false };

/** The order after a click on a column. */
export function nextSort(sort: Sort, by: Sort["by"]): Sort {
  return { by, isReversed: sort.by === by && !sort.isReversed };
}

function difference(a: SpotRowResponse, b: SpotRowResponse, by: Sort["by"]): number {
  if (by === "name") return a.name.localeCompare(b.name);
  return by === "right" ? a.right - b.right : (a.speed ?? 0) - (b.speed ?? 0);
}

/** All rows in this order; those without a speed stand last in an order by speed. */
export function sortRows(rows: readonly SpotRowResponse[], { by, isReversed }: Sort): readonly SpotRowResponse[] {
  const hasNone = ({ speed }: SpotRowResponse) => Number(by === "speed" && speed === undefined);
  return rows.toSorted((a, b) => hasNone(a) - hasNone(b) || difference(a, b, by) * (isReversed ? -1 : 1));
}

/** The rows of the combinations of this length, or all of them. */
export function ofLength(table: SpotTableResponse, length: string): SpotTableResponse {
  if (length === "") return table;
  const rows = table.rows.filter(({ name }) => String(name.length) === length);
  return { count: rows.length, rows };
}

/** How many rows are shown: the first ones, or as many as the page can hold. */
export function rowCount(isAll: boolean): number {
  return isAll ? MOST_ROWS : FIRST_ROWS;
}

/** What the button under a table says; nothing when every row is shown anyway. */
export function moreText(count: number, isAll: boolean): string | undefined {
  if (count <= FIRST_ROWS) return undefined;
  const isCut = count > MOST_ROWS;
  const part = `${String(MOST_ROWS)} of ${String(count)}`;
  if (isAll) return isCut ? `Show fewer (${part} shown)` : "Show fewer";
  return isCut ? `Show ${part}` : `Show all ${String(count)}`;
}

/** The share of right ones, as shown, is too small. */
export function isWeak({ right }: SpotRowResponse): boolean {
  return Math.round(right) < WEAK;
}
