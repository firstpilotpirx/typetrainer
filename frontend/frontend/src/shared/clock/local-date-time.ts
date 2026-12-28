const MINUTES_PER_HOUR = 60;
const MS_PER_MINUTE = 60_000;

const twoDigits = (number: number) => String(number).padStart(2, "0");

/** The moment as a local date and time with its offset; `minutesBehind` is how far the local time is behind UTC. */
export function localDateTime(moment: Date, minutesBehind: number): string {
  const local = new Date(moment.getTime() - minutesBehind * MS_PER_MINUTE).toISOString().replace("Z", "");
  const offset = Math.abs(minutesBehind);
  const hours = twoDigits(Math.floor(offset / MINUTES_PER_HOUR));
  return `${local}${minutesBehind > 0 ? "-" : "+"}${hours}:${twoDigits(offset % MINUTES_PER_HOUR)}`;
}
