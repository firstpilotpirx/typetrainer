import { expect, it } from "vitest";
import { changeText, countText } from "./measure";

it.each([
  ["month", 47.4, 42.6, "+4 since last month"],
  ["day", 48, 49, "-1 since yesterday"],
  ["week", 48.4, 47.6, "0 since last week"],
  ["year", 41, 32, "+9 since last year"],
  ["all", 41, undefined, "since the first test"],
  ["week", 41, undefined, ""],
  ["week", undefined, 40, ""],
] as const)("in the period %s, %s after %s is told as %s", (period, now, before, text) => {
  expect(changeText(period, now, before)).toBe(text);
});

it.each([
  ["tests", 168, "168 tests"],
  ["tests", 1, "1 test"],
  ["practice", 0, "0 exercises"],
  ["practice", 1, "1 exercise"],
] as const)("names %s: %d as %s", (of, count, text) => {
  expect(countText(of, count)).toBe(text);
});
