import type { SpotRowResponse } from "../api";

export type Shown = "accuracy" | "speed";

/** Percent of right ones from which on a key is plain, and below which it is fully red. */
const GOOD = 98;
const BAD = 86;
/** How many percent of the danger colour a fully red key has: its letter stays readable. */
const FULL_TINT = 70;

/** So many percent of a colour on the plain key. */
export const mixed = (colour: "danger" | "success", percent: number) =>
  `color-mix(in srgb, var(--color-${colour}) ${String(percent)}%, var(--color-surface))`;

/** How much of the danger colour a key gets for the numbers of its letter, in whole percents. */
export type TintOf = (letter: SpotRowResponse) => number;

/** From plain at `good` to fully red at `bad`. */
function tint(value: number, good: number, bad: number): number {
  return Math.round(Math.max(0, Math.min(1, (good - value) / (good - bad))) * FULL_TINT);
}

/** The colours of these letters: by speed they are measured against their average. */
export function tintsOf(letters: readonly SpotRowResponse[], shown: Shown): TintOf {
  if (shown === "accuracy") return ({ right }) => tint(right, GOOD, BAD);
  const speeds = letters.flatMap(({ speed }) => speed ?? []);
  const average = speeds.reduce((sum, speed) => sum + speed, 0) / speeds.length;
  return ({ speed = average }) => (average > 0 ? tint(speed, average, average / 2) : 0);
}
