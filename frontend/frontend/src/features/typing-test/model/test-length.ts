import {
  startTimedTestRequestSecondsMax as LONGEST,
  startTimedTestRequestSecondsMin as SHORTEST,
} from "../../../shared/api";
import { timeText } from "./time-text";

const HALF_MINUTE = 30;
const MINUTE = 60;

/** The usual length of a test, in seconds. */
export const USUAL_LENGTH = MINUTE;

/** The first length of practice by steps: about four lines for each of six mistakes. */
export const STEPS_LENGTH = LONGEST;

/** The lengths one click away, in seconds: half a minute, then every whole minute. */
export const READY_LENGTHS: readonly number[] = [
  HALF_MINUTE,
  ...Array.from({ length: LONGEST / MINUTE }, (_, before) => (before + 1) * MINUTE),
];

/** What a wrong length is answered with. */
export const ALLOWED_LENGTHS = `${String(SHORTEST)} to ${String(LONGEST)} seconds`;

export function isReadyLength(seconds: number): boolean {
  return READY_LENGTHS.includes(seconds);
}

/** What the button of a length shows. */
export function lengthName(seconds: number): string {
  if (seconds < MINUTE) return `${String(seconds)} s`;
  return isReadyLength(seconds) ? `${String(seconds / MINUTE)} min` : timeText(seconds);
}

/** The length the user entered; nothing when no test can last so long. */
export function parseLength(text: string): number | undefined {
  if (!/^\d+$/u.test(text.trim())) return undefined;
  const seconds = Number(text);
  return seconds >= SHORTEST && seconds <= LONGEST ? seconds : undefined;
}
