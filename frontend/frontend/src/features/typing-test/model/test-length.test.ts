import { expect, it } from "vitest";
import { ALLOWED_LENGTHS, isReadyLength, lengthName, parseLength, READY_LENGTHS } from "./test-length";

it("offers six lengths by their names", () => {
  expect(READY_LENGTHS).toEqual([30, 60, 120, 180, 240, 300]);
  expect(READY_LENGTHS.map(lengthName)).toEqual(["30 s", "1 min", "2 min", "3 min", "4 min", "5 min"]);
});

it("names a length of the user by its time", () => {
  expect([10, 45, 90, 299].map(lengthName)).toEqual(["10 s", "45 s", "1:30", "4:59"]);
  expect([90, 120].map(isReadyLength)).toEqual([false, true]);
});

it.each([
  { text: "10", seconds: 10 },
  { text: " 90 ", seconds: 90 },
  { text: "300", seconds: 300 },
  { text: "9", seconds: undefined },
  { text: "301", seconds: undefined },
  { text: "", seconds: undefined },
  { text: "90.5", seconds: undefined },
  { text: "-90", seconds: undefined },
  { text: "1e2", seconds: undefined },
])("reads '$text' as $seconds", ({ text, seconds }) => {
  expect(parseLength(text)).toBe(seconds);
});

it("names the allowed lengths", () => {
  expect(ALLOWED_LENGTHS).toBe("10 to 300 seconds");
});
