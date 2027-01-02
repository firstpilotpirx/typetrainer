const PARTS = 4;
const ROUND_TO = 5;

/** The smallest round step of at least that much: a whole number, from 5 on a multiple of 5. */
function roundStep(least: number): number {
  if (least === 0) return ROUND_TO;
  return least < ROUND_TO ? Math.ceil(least) : Math.ceil(least / ROUND_TO) * ROUND_TO;
}

/** The marks of the axis of values: 0 and four even, round steps that hold the highest value. */
export function valueScale(values: readonly number[]): number[] {
  const step = roundStep(Math.max(0, ...values) / PARTS);
  return Array.from({ length: PARTS + 1 }, (_, at) => at * step);
}
