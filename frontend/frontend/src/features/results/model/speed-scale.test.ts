import { expect, it } from "vitest";
import { speedScale } from "./speed-scale";

it.each([
  { speeds: [48, 36], marks: [0, 15, 30, 45, 60] },
  { speeds: [40], marks: [0, 10, 20, 30, 40] },
  { speeds: [40.1], marks: [0, 15, 30, 45, 60] },
  { speeds: [0], marks: [0, 5, 10, 15, 20] },
  { speeds: [], marks: [0, 5, 10, 15, 20] },
])("holds $speeds in $marks", ({ speeds, marks }) => {
  expect(speedScale(speeds)).toEqual(marks);
});
