import { expect, it } from "vitest";
import { ACCURACY_FIRST, moreText, nextSort, sortRows } from "./spot-rows";

const rows = [
  { name: "b", right: 80, speed: 30 },
  { name: "c", right: 85 },
  { name: "a", right: 90, speed: 20 },
];
const names = (sorted: readonly { readonly name: string }[]) => sorted.map((row) => row.name).join("");

it("sorts by every column, the worst first, and the other way round", () => {
  expect(names(sortRows(rows, ACCURACY_FIRST))).toBe("bca");
  expect(names(sortRows(rows, { by: "name", isReversed: false }))).toBe("abc");
  expect(names(sortRows(rows, { by: "name", isReversed: true }))).toBe("cba");
});

it("puts a row without a speed last both ways", () => {
  expect(names(sortRows(rows, { by: "speed", isReversed: false }))).toBe("abc");
  expect(names(sortRows(rows, { by: "speed", isReversed: true }))).toBe("bac");
});

it("a second click on a column turns the order round", () => {
  expect(nextSort(ACCURACY_FIRST, "right")).toEqual({ by: "right", isReversed: true });
  expect(nextSort({ by: "right", isReversed: true }, "right")).toEqual(ACCURACY_FIRST);
  expect(nextSort({ by: "right", isReversed: true }, "speed")).toEqual({ by: "speed", isReversed: false });
});

it.each([
  [8, false, undefined],
  [9, false, "Show all 9"],
  [200, false, "Show all 200"],
  [4100, false, "Show 200 of 4100"],
  [9, true, "Show fewer"],
  [4100, true, "Show fewer (200 of 4100 shown)"],
])("of %d rows, all asked for: %s, the button says %s", (count, isAll, text) => {
  expect(moreText(count, isAll)).toBe(text);
});
