import { expect, it } from "vitest";
import { plotLine } from "./plot-line";

const SIZE = { height: 148.5, bottom: 114, mostLabels: 12 };
const points = (count: number) =>
  Array.from({ length: count }, (_, at) => ({ label: `${String((at + 1) * 5)} s`, value: 30 }));

it("spreads the points over the plot and puts them at their value", () => {
  const { dots } = plotLine(
    [0, 30, 60].map((value) => ({ label: "", value })),
    SIZE,
  );

  expect(dots).toEqual([
    { x: 53, y: 114 },
    { x: 536, y: 59.5 },
    { x: 1019, y: 5 },
  ]);
});

it("labels every point of a short line", () => {
  expect(plotLine(points(12), SIZE).labels).toHaveLength(12);
  expect(plotLine(points(15), { ...SIZE, mostLabels: 15 }).labels).toHaveLength(15);
});

it("labels every second point of a long line, the last one too", () => {
  const { labels } = plotLine(points(24), SIZE);

  expect(labels.map(({ label }) => label)).toEqual(
    [10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120].map((second) => `${String(second)} s`),
  );
});

it("keeps the last label inside the drawing", () => {
  const of = (half?: number) =>
    plotLine(
      [0, 1].map((value) => ({ label: "", value, ...(half && { half }) })),
      SIZE,
    ).labels;

  expect(of(12.5)).toMatchObject([
    { x: 53, textX: 53 },
    { x: 1019, textX: 1011.5, anchor: "middle" },
  ]);
  expect(of()).toMatchObject([
    { x: 53, textX: 53, anchor: "middle" },
    { x: 1019, textX: 1024, anchor: "end" },
  ]);
});

it("draws only the axes without points", () => {
  const { dots, curve, labels, marks } = plotLine([], SIZE);

  expect({ dots, curve, labels }).toEqual({ dots: [], curve: "", labels: [] });
  expect(marks).toHaveLength(5);
});
