export interface ChartPoint {
  readonly x: number;
  readonly y: number;
}

/** A Bezier curve reaches a third of the way with each of its two middle points. */
const THIRD = 3;

function slope(from: ChartPoint, to: ChartPoint): number {
  return (to.y - from.y) / (to.x - from.x);
}

/** The direction of the curve at a point between two others: flat at a top or a bottom, so it never swings over. */
function middleSlope(before: number, after: number): number {
  if (before * after <= 0) return 0;
  return Math.sign(before) * Math.min(Math.abs(before), Math.abs(after), Math.abs(before + after) / (2 * 2));
}

function slopesOf(points: readonly ChartPoint[]): number[] {
  const steps = points.slice(1).map((point, at) => slope(points.at(at) ?? point, point));
  const middle = steps.slice(1).map((after, at) => 2 * middleSlope(steps.at(at) ?? 0, after));
  const [first = 0] = steps;
  const last = steps.at(-1) ?? 0;
  const [afterFirst = first] = middle;
  const beforeLast = middle.at(-1) ?? last;
  return [(THIRD * first - afterFirst) / 2, ...middle, (THIRD * last - beforeLast) / 2];
}

const place = (x: number, y: number) => `${x.toFixed(2)},${y.toFixed(2)}`;

/** The path of a smooth line through the points, from left to right. */
export function curveThrough(points: readonly ChartPoint[]): string {
  const [first] = points;
  if (first === undefined) return "";
  const slopes = slopesOf(points);
  const parts = points.slice(1).map((to, at) => {
    const from = points.at(at) ?? to;
    const third = (to.x - from.x) / THIRD;
    const start = place(from.x + third, from.y + third * (slopes.at(at) ?? 0));
    const end = place(to.x - third, to.y - third * (slopes.at(at + 1) ?? 0));
    return `C${start},${end},${place(to.x, to.y)}`;
  });
  return `M${place(first.x, first.y)}${parts.join("")}`;
}
