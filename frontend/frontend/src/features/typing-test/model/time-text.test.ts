import { expect, it } from "vitest";
import { timeText } from "./time-text";

it.each([
  { seconds: 0, text: "0" },
  { seconds: 59, text: "59" },
  { seconds: 60, text: "1:00" },
  { seconds: 70, text: "1:10" },
  { seconds: 65, text: "1:05" },
  { seconds: 300, text: "5:00" },
])("shows $seconds seconds as $text", ({ seconds, text }) => {
  expect(timeText(seconds)).toBe(text);
});
