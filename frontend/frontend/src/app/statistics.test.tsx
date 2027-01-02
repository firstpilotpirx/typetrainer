import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "./app";

const noRows = { count: 0, rows: [] };
const statistics = {
  tests: 3,
  now: { speed: 47, accuracy: 94, consistency: 72 },
  points: [{ from: "2026-06-01", slot: "two_days", speed: 47, accuracy: 94, consistency: 72 }],
  letters: noRows,
  combinations: noRows,
  words: noRows,
};
const TESTS = "/api/timed-tests";
const YEAR = "/api/statistics?period=year&of=practice";

function trainer(url: string): Response {
  if (url.startsWith("/api/statistics")) return Response.json(statistics);
  if (url === TESTS) return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url === "/api/page-settings")
    return Response.json({ enter_at_line_end: false, keyboard: "standard", layout: "qwerty" });
  return new Response(null, { status: 204 });
}

const fetching = vi.fn((url: string) => Promise.resolve(trainer(url)));
const asked = (path: string) => fetching.mock.calls.filter(([url]) => url === path).length;
const openPlace = (name: string) => userEvent.click(screen.getByRole("button", { name }));

beforeEach(() => {
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

it("Opened without a test before", async () => {
  render(<App />);
  await screen.findByRole("timer");

  await openPlace("Statistics");

  expect(await screen.findByText("3 tests")).toBeVisible();
  expect(screen.getByRole("button", { name: "Statistics" })).toHaveAttribute("aria-current", "page");
  expect(screen.getByRole("button", { name: "Courses" })).not.toHaveAttribute("aria-current");
  expect(fetching.mock.calls.filter(([url]) => url.startsWith("/api/lessons"))).toEqual([]);
});

it("leaves the running test and shows a new text on the way back", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("the");

  await openPlace("Statistics");

  expect(screen.queryByRole("timer")).toBeNull();
  await openPlace("Test");
  expect(await screen.findByRole("timer")).toHaveClass("text-text-muted");
  expect(asked(TESTS)).toBe(2);
});

it("keeps the choice and counts anew each time it opens", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Statistics");
  await screen.findByText("3 tests");
  await userEvent.click(screen.getByRole("radio", { name: "Year" }));
  await userEvent.click(screen.getByRole("radio", { name: "Practice" }));
  await userEvent.click(await screen.findByRole("button", { name: /^Accuracy ?94/u }));
  expect(asked(YEAR)).toBe(1);

  await openPlace("Courses");
  expect(screen.queryByRole("radio", { name: "Year" })).toBeNull();
  await openPlace("Statistics");

  expect(screen.getByRole("radio", { name: "Year" })).toBeChecked();
  expect(screen.getByRole("radio", { name: "Practice" })).toBeChecked();
  expect(await screen.findByRole("heading", { name: "Accuracy" })).toBeVisible();
  expect(asked(YEAR)).toBe(2);
});
