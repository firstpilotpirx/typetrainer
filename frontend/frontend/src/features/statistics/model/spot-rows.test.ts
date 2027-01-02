import { expect, it } from "vitest";
import { cutText, isWeak, moreText, ofLength } from "./spot-rows";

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

it("names the part of a list that is shown", () => {
  expect(cutText("newest", 250)).toBe("The newest 200 of 250.");
  expect(cutText("first", 200)).toBeUndefined();
});

it("keeps the combinations of one length", () => {
  const rows = [
    { name: "th", right: 89.4 },
    { name: "the", right: 89.6 },
  ];
  expect(ofLength({ count: 2, rows }, "3")).toEqual({ count: 1, rows: rows.slice(1) });
  expect(ofLength({ count: 2, rows }, "")).toEqual({ count: 2, rows });
  expect(rows.map(isWeak)).toEqual([true, false]);
});
