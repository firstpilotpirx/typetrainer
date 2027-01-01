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

/** Says that a list holds only some of its rows; nothing when it holds all of them. */
export function cutText(which: "first" | "newest", count: number): string | undefined {
  return count > MOST_ROWS ? `The ${which} ${String(MOST_ROWS)} of ${String(count)}.` : undefined;
}

/** The share of right ones, as shown, is too small. */
export function isWeak({ right }: SpotRowResponse): boolean {
  return Math.round(right) < WEAK;
}
