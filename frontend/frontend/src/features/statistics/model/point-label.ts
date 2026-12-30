import type { PeriodRequest, ProgressPointResponse } from "../../../shared/api";

const YEAR_END = 4;
const TIME_START = 11;
const TIME_END = 16;
const MONTHS_OF_QUARTER = 3;

type DateParts = Pick<Intl.DateTimeFormatOptions, "weekday" | "month" | "day" | "year">;

function partsOf(slot: ProgressPointResponse["slot"], period: PeriodRequest): DateParts {
  if (slot === "month") return period === "all" ? { month: "short", year: "numeric" } : { month: "short" };
  return period === "week" ? { weekday: "short" } : { month: "short", day: "numeric" };
}

/** The name of a point under the line: its time, day, month, quarter or year, as the trainer dated it. */
export function pointLabel(
  { from, slot }: Pick<ProgressPointResponse, "from" | "slot">,
  period: PeriodRequest,
): string {
  const year = from.slice(0, YEAR_END);
  if (slot === "test") return from.slice(TIME_START, TIME_END);
  if (slot === "year") return year;
  // A date without a time is midnight in UTC, so it is also read in UTC.
  const date = new Date(from);
  if (slot === "quarter") return `${year} Q${String(Math.floor(date.getUTCMonth() / MONTHS_OF_QUARTER) + 1)}`;
  return date.toLocaleDateString("en-US", { ...partsOf(slot, period), timeZone: "UTC" });
}
