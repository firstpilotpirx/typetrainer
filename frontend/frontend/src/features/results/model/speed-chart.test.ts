import { expect, it } from "vitest";
import { speedChart } from "./speed-chart";

const points = (count: number) => Array.from({ length: count }, (_, at) => ({ second: (at + 1) * 5, speed: 30 }));

it("spreads the points over the plot and puts them at their speed", () => {
  const { dots } = speedChart([
    { second: 5, speed: 0 },
    { second: 10, speed: 30 },
    { second: 15, speed: 60 },
  ]);

  expect(dots).toEqual([
    { x: 53, y: 113.5 },
    { x: 536, y: 59 },
    { x: 1019, y: 4.5 },
  ]);
});

it("labels every point of a short test", () => {
  expect(speedChart(points(12)).times).toHaveLength(12);
});

it("labels every second point of a long test, the last one too", () => {
  const { times } = speedChart(points(24));

  expect(times.map(({ second }) => second)).toEqual([10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120]);
});

it("draws only the axes without points", () => {
  const { dots, curve, times, speeds } = speedChart([]);

  expect({ dots, curve, times }).toEqual({ dots: [], curve: "", times: [] });
  expect(speeds).toHaveLength(5);
});
