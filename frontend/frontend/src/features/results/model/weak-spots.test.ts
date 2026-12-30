import { expect, it } from "vitest";
import type { WeakSpotReportResponse, WeakSpotResponse } from "../../../shared/api";
import { barWidth, practiceOf, spotText, worstPractice } from "./weak-spots";

const spot = (name: string, what: WeakSpotResponse["what"]): WeakSpotResponse => ({
  name,
  what,
  group: "all",
  right: 80_000,
});
const found = (...spots: WeakSpotResponse[]) => ({ state: "found", spots }) as const;
const symbols = found(spot("7", "numbers"), spot("{", "symbols"), spot("0", "numbers"));
const nothing: WeakSpotReportResponse = {
  letters: found(),
  combinations: found(),
  words: found(),
  symbols: found(),
  mixed_up: [],
  keyboard_letters: [],
};

it.each([
  ["combinations", ["th"], { combinations: found(spot("th", "combinations")), letters: found(spot("r", "letters")) }],
  ["letters", ["r"], { letters: found(spot("r", "letters")), words: found(spot("their", "words")) }],
  ["words", ["their"], { words: found(spot("their", "words")), symbols }],
  ["symbols", ["{"], { symbols }],
  ["numbers", ["7"], { symbols: found(spot("7", "numbers")) }],
])("All listed spots: practises the %s first", (what, chosen, report) => {
  expect(worstPractice({ ...nothing, ...report })).toMatchObject({ what, chosen });
});

it("has no practice without a spot", () => {
  expect(worstPractice(nothing)).toBeUndefined();
  expect(practiceOf([])).toBeUndefined();
});

it("tells the share of right ones and the time in whole numbers", () => {
  expect(spotText({ ...spot("r", "letters"), right: 85_600, delay_ms: 340 })).toBe("86 % · 340 ms");
  expect(spotText(spot("r", "letters"))).toBe("80 %");
});

it.each([
  [100_000, "0%"],
  [85_000, "50%"],
  [70_000, "100%"],
  [20_000, "100%"],
])("the bar of %d thousandths of a percent is %s wide", (right, width) => {
  expect(barWidth(right)).toBe(width);
});
