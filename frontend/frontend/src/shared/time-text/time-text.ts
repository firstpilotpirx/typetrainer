const SECONDS_PER_MINUTE = 60;
const DATE_END = 10;
const TIME_START = 11;
const TIME_END = 16;

/** Whole seconds as minutes and the seconds over them. */
export function durationText(seconds: number): string {
  const over = seconds % SECONDS_PER_MINUTE;
  const minutes = (seconds - over) / SECONDS_PER_MINUTE;
  const parts = [minutes > 0 && `${String(minutes)} min`, (over > 0 || minutes === 0) && `${String(over)} s`];
  return parts.filter(Boolean).join(" ");
}

/** The date and the time of a moment as the trainer dated it. */
export function momentText(moment: string): string {
  // A date without a time is midnight in UTC, so it is also read in UTC.
  const date = new Date(moment.slice(0, DATE_END));
  const day = date.toLocaleDateString("en-US", { month: "short", day: "numeric", timeZone: "UTC" });
  return `${day}, ${moment.slice(TIME_START, TIME_END)}`;
}
