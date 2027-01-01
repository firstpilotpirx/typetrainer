import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "./app";

const TEST = "0".repeat(32);
const corrections = { mistakes: 0, corrected: 0, left: 0, erased: 0, seconds: 0, share: 0 };
const numbers = { started_at: "2026-06-30T18:10:00.000+02:00", seconds: 60, speed: 47, accuracy: 94 };
const noRows = { count: 0, rows: [] };
const statistics = { tests: 0, points: [], letters: noRows, combinations: noRows, words: noRows };
const noSpots = { state: "none", spots: [] };
const weakSpots = {
  letters: noSpots,
  combinations: noSpots,
  words: noSpots,
  symbols: noSpots,
  mixed_up: [],
  keyboard_letters: [],
};

const answers: readonly (readonly [RegExp, unknown])[] = [
  [/review$/u, { ...numbers, corrections, text: [{ letters: "the", mark: "right" }], mistakes: [] }],
  [/statistics\/tests/u, { count: 1, corrections, rows: [{ ...numbers, test: TEST, mistakes: 0, left: 0 }] }],
  [/api\/statistics/u, statistics],
  [/timed-tests$/u, { id: TEST, seconds: 60, words: ["their", "house"] }],
  [/page-settings$/u, { enter_at_line_end: false, keyboard: "standard", layout: "qwerty" }],
  [/finish$/u, { speed: 41.6, accuracy: 90.9, consistency: 70.2, speed_by_time: [] }],
  [/weak-spots$/u, weakSpots],
];
const fetching = vi.fn((url: string) => {
  const found = answers.find(([path]) => path.test(url));
  return Promise.resolve(found ? Response.json(found[1]) : new Response(null, { status: 204 }));
});
const asked = (part: string) => fetching.mock.calls.filter(([url]) => url.includes(part)).length;
const press = async (name: string | RegExp) => userEvent.click(await screen.findByRole("button", { name }));
const choose = async (name: string) => userEvent.click(await screen.findByRole("radio", { name }));
const review = () => screen.findByRole("heading", { name: "Jun 30, 18:10" });

beforeEach(() => {
  vi.stubGlobal("fetch", fetching);
  vi.stubGlobal("scrollTo", vi.fn());
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

async function openResults() {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("the{Escape}");
  await choose("This test");
}

async function openReviewOfHistory() {
  render(<App />);
  await screen.findByRole("timer");
  await press("Statistics");
  await choose("History");
  await choose("Year");
  await press("Jun 30, 18:10");
  await review();
}

it("From the results", async () => {
  await openResults();

  await press("What you typed");

  expect(await review()).toBeVisible();
  expect(asked(`/api/tests/${TEST}/review`)).toBe(1);
  expect(screen.queryByRole("group", { name: "Consistency" })).toBeNull();
  await press("← Results");
  expect(screen.getByRole("group", { name: "Consistency" })).toBeVisible();
  expect(screen.getByRole("radio", { name: "This test" })).toBeChecked();
});

it("a new test leaves the review", async () => {
  await openResults();
  await press("What you typed");
  await review();

  await press("Test");

  expect(await screen.findByRole("timer")).toBeVisible();
  expect(screen.queryByRole("button", { name: "← Results" })).toBeNull();
});

it("Back to the list", async () => {
  await openReviewOfHistory();
  expect(screen.queryByRole("radio", { name: "Year" })).toBeNull();
  const before = asked("statistics/tests");

  await press("← All tests");

  expect(screen.getByRole("button", { name: "Jun 30, 18:10" })).toBeVisible();
  expect(screen.getByRole("radio", { name: "History" })).toBeChecked();
  expect(screen.getByRole("radio", { name: "Year" })).toBeChecked();
  expect(asked("statistics/tests")).toBe(before);
});

it("the menu leads from a review back to the statistics", async () => {
  await openReviewOfHistory();

  await press("Statistics");

  expect(screen.getByRole("radio", { name: "History" })).toBeVisible();
  expect(screen.queryByRole("button", { name: "← All tests" })).toBeNull();
});
