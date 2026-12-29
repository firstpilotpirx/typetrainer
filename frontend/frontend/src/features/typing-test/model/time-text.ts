const SECONDS_PER_MINUTE = 60;
const SECOND_DIGITS = 2;

/** A time as the clock shows it: seconds below one minute, minutes and seconds from there on. */
export function timeText(seconds: number): string {
  if (seconds < SECONDS_PER_MINUTE) return String(seconds);
  const rest = String(seconds % SECONDS_PER_MINUTE).padStart(SECOND_DIGITS, "0");
  return `${String(Math.floor(seconds / SECONDS_PER_MINUTE))}:${rest}`;
}
