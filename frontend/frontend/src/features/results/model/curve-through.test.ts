import { expect, it } from "vitest";
import { curveThrough } from "./curve-through";

it("has nothing to draw without points", () => {
  expect(curveThrough([])).toBe("");
});

it("begins at a single point", () => {
  expect(curveThrough([{ x: 1, y: 2 }])).toBe("M1.00,2.00");
});

it("joins two points by a straight line", () => {
  const path = curveThrough([
    { x: 0, y: 0 },
    { x: 30, y: 60 },
  ]);

  expect(path).toBe("M0.00,0.00C10.00,20.00,20.00,40.00,30.00,60.00");
});

it("is flat at a top, so it does not rise over it", () => {
  const path = curveThrough([
    { x: 0, y: 30 },
    { x: 30, y: 0 },
    { x: 60, y: 30 },
  ]);

  expect(path).toContain("20.00,0.00,30.00,0.00C40.00,0.00,");
});

it("keeps its direction through a point on the way", () => {
  const path = curveThrough([
    { x: 0, y: 0 },
    { x: 30, y: 30 },
    { x: 60, y: 60 },
  ]);

  expect(path).toBe("M0.00,0.00C10.00,10.00,20.00,20.00,30.00,30.00C40.00,40.00,50.00,50.00,60.00,60.00");
});
