import type { SpeedPointResponse } from "../../../shared/api";
import { type ChartPoint, curveThrough } from "./curve-through";
import { speedScale } from "./speed-scale";

/** The drawing and the plot in it, in the units of the drawing. */
export const PLOT = { width: 1024, height: 149, left: 53, right: 1019, top: 4.5, bottom: 113.5 } as const;
/** More labels than this would touch each other. */
const MOST_LABELS = 12;

interface SpeedMark {
  readonly speed: number;
  readonly y: number;
}

interface TimeMark {
  readonly second: number;
  readonly x: number;
}

export interface SpeedChart {
  readonly dots: readonly ChartPoint[];
  readonly curve: string;
  readonly speeds: readonly SpeedMark[];
  readonly times: readonly TimeMark[];
}

/** Where everything of the speed chart stands; the points are spread evenly. */
export function speedChart(points: readonly SpeedPointResponse[]): SpeedChart {
  const marks = speedScale(points.map(({ speed }) => speed));
  const highest = marks.at(-1) ?? 1;
  const yOf = (speed: number) => PLOT.bottom - (speed / highest) * (PLOT.bottom - PLOT.top);
  const gap = (PLOT.right - PLOT.left) / Math.max(1, points.length - 1);
  const xOf = (at: number) => PLOT.left + at * gap;
  const dots = points.map(({ speed }, at) => ({ x: xOf(at), y: yOf(speed) }));
  const every = Math.ceil(points.length / MOST_LABELS);
  return {
    dots,
    curve: curveThrough(dots),
    speeds: marks.map((speed) => ({ speed, y: yOf(speed) })),
    // Counted from the end, so the end of the test always has its label.
    times: points
      .map(({ second }, at) => ({ second, x: xOf(at) }))
      .filter((_, at) => (points.length - 1 - at) % every === 0),
  };
}
