import { expect, it } from "vitest";
import { durationText, momentText } from "./time-text";

it.each([
  [0, "0 s"],
  [30, "30 s"],
  [60, "1 min"],
  [97, "1 min 37 s"],
  [300, "5 min"],
])("tells %d seconds as %s", (seconds, text) => {
  expect(durationText(seconds)).toBe(text);
});

it("tells a moment by the clock of the place where it was typed", () => {
  expect(momentText("2026-06-30T00:10:00.120-11:00")).toBe("Jun 30, 00:10");
});
