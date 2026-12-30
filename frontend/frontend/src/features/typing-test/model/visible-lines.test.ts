import { expect, it } from "vitest";
import { textLines } from "./text-lines";
import { visibleLines } from "./visible-lines";

/** Five lines of four words, 40 letters each. */
const lines = textLines(
  Array.from({ length: 20 }, () => "abcdefghi"),
  false,
);
const starts = (cursor: number) => visibleLines(lines, cursor).map(({ start }) => start);

it("shows a short text whole", () => {
  const short = textLines(["their", "house"], false);

  expect(visibleLines(short, 0)).toEqual([{ start: 0, letters: "their house " }]);
});

it("shows the first three lines while the cursor is in the first two", () => {
  expect(starts(0)).toEqual([0, 40, 80]);
  expect(starts(79)).toEqual([0, 40, 80]);
});

it("keeps the line of the cursor in the middle", () => {
  expect(starts(80)).toEqual([40, 80, 120]);
});

it("stops at the last line", () => {
  expect(starts(200)).toEqual([80, 120, 160]);
});
