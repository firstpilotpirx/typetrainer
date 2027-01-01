import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { TrainedMistakeResponse } from "../../../shared/api";
import { ResultsScreen } from "./results-screen";

const results = {
  speed: 41.6,
  accuracy: 94.2,
  consistency: 71.4,
  speed_by_time: [
    { second: 5, speed: 48 },
    { second: 10, speed: 36.4 },
  ],
};

const onReview = vi.fn();

function show(onNewTest = vi.fn(), trained?: TrainedMistakeResponse[]) {
  const keyboard = { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() } as const;
  const shown = trained === undefined ? results : { ...results, trained };
  render(
    <ResultsScreen
      test="t1"
      results={shown}
      keyboard={keyboard}
      onNewTest={onNewTest}
      onReview={onReview}
      onPractise={vi.fn()}
    />,
  );
}

beforeEach(() => {
  vi.stubGlobal(
    "fetch",
    vi.fn(() => new Promise(() => undefined)),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
  onReview.mockClear();
});

it("shows the three figures as whole numbers", () => {
  show();

  expect(screen.getByRole("group", { name: "Speed" })).toHaveTextContent("42wpm");
  expect(screen.getByRole("group", { name: "Accuracy" })).toHaveTextContent("94%");
  expect(screen.getByRole("group", { name: "Consistency" })).toHaveTextContent("71%");
});

it("draws the speed during the test and tells it in words", () => {
  show();

  const chart = screen.getByRole("img", { name: "Speed during the test, 5 s: 48 wpm, 10 s: 36 wpm" });
  expect(chart.querySelectorAll("circle")).toHaveLength(2);
  expect(chart).toHaveTextContent("5 s10 s");
});

it("asks for a new test", async () => {
  const onNewTest = vi.fn();
  show(onNewTest);

  await userEvent.click(screen.getByRole("button", { name: /New test/u }));

  expect(onNewTest).toHaveBeenCalledOnce();
});

const passed = {
  what: "letters",
  name: "b",
  first_right: 84_000,
  last_right: 97_200,
  step: "mixed",
  passed: true,
} as const;
const stopped = {
  what: "combinations",
  name: "ght",
  first_right: 80_000,
  last_right: 92_000,
  step: "words",
  passed: false,
} as const;

it("Passed and stopped", () => {
  show(vi.fn(), [passed, stopped]);

  expect(screen.getByRole("heading", { name: "Trained mistakes" })).toBeVisible();
  const cards = within(screen.getByRole("list", { name: "Trained mistakes" })).getAllByRole("listitem");
  expect(cards.map(({ textContent }) => textContent)).toEqual(["bPassed84 % → 97 %", "ghtStopped at Words80 % → 92 %"]);
  expect(screen.getByRole("group", { name: "Speed" })).toHaveTextContent("42wpm");
  expect(screen.getByRole("img", { name: /^Speed during the practice/u })).toBeVisible();
});

it("results by steps have no weak spots and no keyboard, and ask for none", async () => {
  const onNewTest = vi.fn();
  show(onNewTest, [passed]);

  expect(fetch).not.toHaveBeenCalled();
  expect(screen.queryByRole("heading", { name: "Weak spots" })).toBeNull();
  expect(screen.queryByRole("combobox", { name: "Keyboard" })).toBeNull();
  expect(screen.queryByRole("button", { name: /New test/u })).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: /Practise again/u }));
  expect(onNewTest).toHaveBeenCalledOnce();
});

it("says when no line was finished", () => {
  show(vi.fn(), []);

  expect(screen.getByText("No line was finished.")).toBeVisible();
  expect(screen.queryByRole("list", { name: "Trained mistakes" })).toBeNull();
});

it.each([{ trained: undefined }, { trained: [passed] }])("leads to what was typed: $trained", async ({ trained }) => {
  show(vi.fn(), trained);

  await userEvent.click(screen.getByRole("button", { name: "What you typed" }));

  expect(onReview).toHaveBeenCalledOnce();
});
