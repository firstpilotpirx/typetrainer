import { expect, it } from "vitest";
import { pointLabel } from "./point-label";

it.each([
  ["day", "test", "2026-06-30T00:10:00.120-11:00", "00:10"],
  ["week", "day", "2026-06-29", "Mon"],
  ["month", "two_days", "2026-06-01", "Jun 1"],
  ["year", "month", "2025-07-01", "Jul"],
  ["all", "day", "2026-06-29", "Jun 29"],
  ["all", "week", "2026-06-29", "Jun 29"],
  ["all", "month", "2025-12-01", "Dec 2025"],
  ["all", "quarter", "2024-07-01", "2024 Q3"],
  ["all", "quarter", "2025-10-01", "2025 Q4"],
  ["all", "year", "2024-01-01", "2024"],
] as const)("in the period %s a %s from %s is named %s", (period, slot, from, label) => {
  expect(pointLabel({ from, slot }, period)).toBe(label);
});
