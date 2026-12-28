const PARTS = 4;
const ROUND_TO = 5;

/** The marks of the speed axis: 0 and four even, round steps that hold the highest speed. */
export function speedScale(speeds: readonly number[]): number[] {
  const step = Math.max(1, Math.ceil(Math.max(0, ...speeds) / PARTS / ROUND_TO)) * ROUND_TO;
  return Array.from({ length: PARTS + 1 }, (_, at) => at * step);
}
