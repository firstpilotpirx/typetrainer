import { type ChartPoint, curveThrough } from "./curve-through";
import { valueScale } from "./value-scale";

/** The width of the drawing and the plot in it, in the units of the drawing. */
export const PLOT = { width: 1024, left: 53, right: 1019, top: 5 } as const;
/** A point of the line: what stands under it and how high it is. */
export interface LinePoint {
  readonly label: string;
  readonly value: number;
}

export interface LineSize {
  /** The height of the drawing; it is 1024 wide. */
  readonly height: number;
  /** Where the plot ends; the labels stand under it. */
  readonly bottom: number;
  /** More labels than this would touch each other. */
  readonly mostLabels: number;
}

interface Label {
  readonly label: string;
  /** The place of its mark. */
  readonly x: number;
  /** The place of the text: under its mark; the last one ends at the edge of the drawing. */
  readonly textX: number;
  readonly anchor: "middle" | "end";
}

interface PlottedLine {
  readonly dots: readonly ChartPoint[];
  readonly curve: string;
  readonly marks: readonly { readonly value: number; readonly y: number }[];
  readonly labels: readonly Label[];
}

function labelAt({ label }: LinePoint, x: number): Label {
  if (x === PLOT.right) return { label, x, textX: PLOT.width, anchor: "end" };
  return { label, x, textX: x, anchor: "middle" };
}

/** Where everything of the chart stands; the points are spread evenly. */
export function plotLine(points: readonly LinePoint[], { bottom, mostLabels }: LineSize): PlottedLine {
  const marks = valueScale(points.map(({ value }) => value));
  const highest = marks.at(-1) ?? 1;
  const yOf = (value: number) => bottom - (value / highest) * (bottom - PLOT.top);
  const gap = (PLOT.right - PLOT.left) / Math.max(1, points.length - 1);
  const xOf = (at: number) => PLOT.left + at * gap;
  const dots = points.map(({ value }, at) => ({ x: xOf(at), y: yOf(value) }));
  const every = Math.ceil(points.length / mostLabels);
  return {
    dots,
    curve: curveThrough(dots),
    marks: marks.map((value) => ({ value, y: yOf(value) })),
    // Counted from the end, so the last point always has its label.
    labels: points
      .map((point, at) => labelAt(point, xOf(at)))
      .filter((_, at) => (points.length - 1 - at) % every === 0),
  };
}
