import { expect, it } from "vitest";
import { nextSort, sortRows } from "./sort-rows";

const rows = [
  { name: "b", right: 80, speed: 30 },
  { name: "c", right: 85, speed: undefined },
  { name: "a", right: 90, speed: 20 },
];
type Row = (typeof rows)[number];
const names = (valueOf: (row: Row) => string | number | undefined, isReversed: boolean) =>
  sortRows(rows, valueOf, isReversed)
    .map(({ name }) => name)
    .join("");

it("sorts by numbers and by the alphabet, and the other way round", () => {
  expect(names(({ right }) => right, false)).toBe("bca");
  expect(names(({ right }) => right, true)).toBe("acb");
  expect(names(({ name }) => name, false)).toBe("abc");
  expect(names(({ name }) => name, true)).toBe("cba");
});

it("puts a row without a value last both ways", () => {
  expect(names(({ speed }) => speed, false)).toBe("abc");
  expect(names(({ speed }) => speed, true)).toBe("bac");
});

it("a second click on a column turns the order round", () => {
  expect(nextSort(undefined, "right")).toEqual({ by: "right", isReversed: false });
  expect(nextSort({ by: "right", isReversed: false }, "right")).toEqual({ by: "right", isReversed: true });
  expect(nextSort({ by: "right", isReversed: true }, "right")).toEqual({ by: "right", isReversed: false });
  expect(nextSort({ by: "right", isReversed: true }, "speed")).toEqual({ by: "speed", isReversed: false });
});
