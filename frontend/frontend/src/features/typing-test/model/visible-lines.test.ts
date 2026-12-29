import { expect, it } from "vitest";
import { visibleLines } from "./visible-lines";

const word = "abcdefghi";
/** Five lines of four words, 40 letters each. */
const text = Array.from({ length: 20 }, () => word).join(" ");
const starts = (cursor: number) => visibleLines(text, cursor).map(({ start }) => start);

it("cuts the text at spaces into lines of at most 44 letters", () => {
  const lines = visibleLines("their house would never change after three other people learned", 0);

  expect(lines).toEqual([
    { start: 0, letters: "their house would never change after three " },
    { start: 43, letters: "other people learned " },
  ]);
});

it("shows the first three lines while the cursor is in the first two", () => {
  expect(starts(0)).toEqual([0, 40, 80]);
  expect(starts(79)).toEqual([0, 40, 80]);
});

it("keeps the line of the cursor in the middle", () => {
  expect(starts(80)).toEqual([40, 80, 120]);
});

it("stops at the last line", () => {
  expect(starts(text.length)).toEqual([80, 120, 160]);
});

it("gives a word longer than a line a line of its own", () => {
  const long = "a".repeat(50);

  expect(visibleLines(`${long} b`, 0)).toEqual([
    { start: 0, letters: `${long} ` },
    { start: 51, letters: "b " },
  ]);
});
