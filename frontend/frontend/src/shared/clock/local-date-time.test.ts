import { expect, it } from "vitest";
import { localDateTime } from "./local-date-time";

const moment = new Date("2026-01-31T23:30:00.120Z");

it.each([
  { behind: -60, text: "2026-02-01T00:30:00.120+01:00" },
  { behind: 0, text: "2026-01-31T23:30:00.120+00:00" },
  { behind: 210, text: "2026-01-31T20:00:00.120-03:30" },
])("writes $text", ({ behind, text }) => {
  expect(localDateTime(moment, behind)).toBe(text);
});
