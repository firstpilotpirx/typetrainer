const THOUSANDTHS = 1000;

/** A share in thousandths of a percent as a whole number of percents. */
export function percentText(share: number): string {
  return `${String(Math.round(share / THOUSANDTHS))} %`;
}
