import { expect, it } from "vitest";
import { valueScale } from "./value-scale";

it.each([
  { values: [48, 36], marks: [0, 15, 30, 45, 60] },
  { values: [40], marks: [0, 10, 20, 30, 40] },
  { values: [40.1], marks: [0, 15, 30, 45, 60] },
  { values: [9, 10, 6], marks: [0, 3, 6, 9, 12] },
  { values: [2], marks: [0, 1, 2, 3, 4] },
  { values: [0], marks: [0, 5, 10, 15, 20] },
  { values: [], marks: [0, 5, 10, 15, 20] },
])("holds $values in $marks", ({ values, marks }) => {
  expect(valueScale(values)).toEqual(marks);
});
