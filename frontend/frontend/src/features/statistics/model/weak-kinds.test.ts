import { expect, it } from "vitest";
import { stateText, thenText, WEAK_STATES } from "./weak-kinds";

it("tells a state with its sign", () => {
  expect(WEAK_STATES.map((state) => stateText(state))).toEqual(["+ New", "↓ Worse", "= Same", "↑ Better", "✓ Learned"]);
});

it.each([
  ["day", "when the day began"],
  ["week", "when the week began"],
  ["month", "when the month began"],
  ["year", "when the year began"],
  ["all", "when it became weak"],
] as const)("in the period %s then is %s", (period, text) => {
  expect(thenText(period)).toBe(text);
});
