import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { SpotStatisticsResponse, StatisticsResponse } from "../../../shared/api";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { StatisticsScreen, useStatistics } from ".";

const NO_ROWS = { count: 0, rows: [] };
const NOTHING: StatisticsResponse = { tests: 0, points: [], letters: NO_ROWS, combinations: NO_ROWS, words: NO_ROWS };

const table = (...rows: [name: string, right: number, speed?: number][]) => ({
  count: rows.length,
  rows: rows.map(([name, right, speed]) => ({ name, right, ...(speed !== undefined && { speed }) })),
});
const day = (from: string, speed: number, accuracy: number) =>
  ({ from, slot: "two_days", speed, accuracy, consistency: 70 }) as const;
const MONTH: StatisticsResponse = {
  tests: 168,
  now: { speed: 47.4, accuracy: 94.2, consistency: 72 },
  before: { speed: 42.6, accuracy: 95, consistency: 72.3 },
  points: [day("2026-06-01", 39, 92), day("2026-06-03", 42, 93.6)],
  letters: table(["b", 86, 31], ["r", 89.6, 35], ["y", 91]),
  combinations: table(["br", 81, 27], ["the", 82, 28], ["ing", 88, 36], ["ough", 90, 30]),
  words: NO_ROWS,
};
const TH: SpotStatisticsResponse = {
  now: { speed: 34, accuracy: 84 },
  points: [{ from: "2026-06-03", slot: "two_days", accuracy: 84 }],
};

let answers: Map<string, unknown>;
const fetching = vi.fn<(url: string) => Promise<Response>>();
const allTests = (period: string, of = "tests") => `/api/statistics?period=${period}&of=${of}`;
const spotOf = (period: string, what: string, name: string) =>
  `/api/statistics/spot?period=${period}&of=tests&what=${what}&name=${name}`;

beforeEach(() => {
  answers = new Map([[allTests("month"), MONTH]]);
  fetching.mockImplementation((url) =>
    Promise.resolve(Response.json(answers.get(url) ?? (url.includes("/spot") ? { points: [] } : NOTHING))),
  );
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockReset();
});

const KEYBOARD: KeyboardChoice = { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() };

function Opened() {
  return <StatisticsScreen {...useStatistics(true)} keyboard={KEYBOARD} onOpenTest={vi.fn()} />;
}

const show = () => render(<Opened />);
const choose = (name: string) => userEvent.click(screen.getByRole("radio", { name }));
const press = async (name: string | RegExp) => userEvent.click(await screen.findByRole("button", { name }));
/** The large number with this name; the head of a column has the same name, but no number. */
const figure = (label: string) =>
  screen.findByRole("button", { name: (name) => name.startsWith(label) && /\d|–/u.test(name) });
const chart = () => screen.getByRole("img");
const rowsOf = (name: string) =>
  within(screen.getByRole("table", { name }))
    .getAllByRole("row")
    .slice(1)
    .map(({ textContent }) => textContent);
const manyCombinations = (count: number) =>
  table(...Array.from({ length: count }, (_, at): [string, number, number] => [`c${String(at)}`, 80, 1000 - at]));

it("shows the numbers, the progress and the tables of the last month", async () => {
  show();

  expect(await figure("Speed")).toHaveTextContent("Speed47wpm+4 since last month");
  expect(await figure("Accuracy")).toHaveTextContent("Accuracy94%-1 since last month");
  expect(await figure("Consistency")).toHaveTextContent("Consistency72%0 since last month");
  expect(screen.getByText("168 tests")).toBeVisible();
  expect(screen.getByRole("radio", { name: "Month" })).toBeChecked();
  expect(screen.getByRole("radio", { name: "Tests" })).toBeChecked();
  expect(chart()).toHaveAccessibleName("Speed, Jun 1: 39 wpm, Jun 3: 42 wpm");
  expect(rowsOf("Letters")).toEqual(["b86 %31 wpm", "r90 %35 wpm", "y91 %–"]);
  const letters = within(screen.getByRole("table", { name: "Letters" }));
  expect(letters.getByText("86 %")).toHaveClass("text-danger");
  expect(letters.getByText("90 %")).not.toHaveClass("text-danger");
});

it("Better than before: the difference is that of the numbers on the screen", async () => {
  answers.set(allTests("month"), { ...MONTH, before: { speed: 43, accuracy: 94, consistency: 72 } });
  show();

  expect(await figure("Speed")).toHaveTextContent("47wpm+4 since last month");
});

it("No tests in the period", async () => {
  show();
  await figure("Speed");

  await choose("Day");

  expect(await screen.findByText("No tests in this period.")).toBeVisible();
  expect(screen.queryByRole("table")).toBeNull();
  expect(screen.queryByRole("img")).toBeNull();
});

it.each([
  { trainer: "is silent", answer: () => Promise.reject(new TypeError("failed")) },
  {
    trainer: "cannot read the journal",
    answer: () => Promise.resolve(Response.json({ message: "the journal cannot be used" }, { status: 500 })),
  },
])("Statistics cannot be loaded: the trainer $trainer", async ({ answer }) => {
  fetching.mockImplementation(answer);
  show();

  expect(await screen.findByText("The statistics could not be loaded.")).toBeVisible();
  expect(screen.queryByRole("table")).toBeNull();
});

it("Practice alone", async () => {
  answers.set(allTests("month", "practice"), {
    ...MONTH,
    tests: 2,
    now: { speed: 20, accuracy: 90, consistency: 60 },
  });
  show();
  await figure("Speed");

  await choose("Practice");

  expect(await screen.findByText("2 exercises")).toBeVisible();
  expect(await figure("Speed")).toHaveTextContent("20wpm");
  await choose("Day");
  expect(await screen.findByText("No practice in this period.")).toBeVisible();
});

it("Nothing before", async () => {
  answers.set(allTests("week"), { ...MONTH, tests: 1, before: undefined });
  show();
  await choose("Week");

  expect(await screen.findByText("1 test")).toBeVisible();
  expect(await figure("Speed")).toHaveTextContent(/^Speed47wpm$/u);
});

it("Another number is chosen", async () => {
  show();
  expect(await figure("Speed")).toHaveAttribute("aria-pressed", "true");
  const asked = fetching.mock.calls.length;

  await userEvent.click(await figure("Accuracy"));

  expect(chart()).toHaveAccessibleName("Accuracy, Jun 1: 92 %, Jun 3: 94 %");
  expect(screen.getByRole("heading", { name: "Accuracy" })).toBeVisible();
  expect(await figure("Accuracy")).toHaveAttribute("aria-pressed", "true");
  expect(await figure("Speed")).toHaveAttribute("aria-pressed", "false");
  expect(fetching).toHaveBeenCalledTimes(asked);
});

it("Nothing with enough samples", async () => {
  show();
  await figure("Speed");

  expect(within(screen.getByRole("region", { name: "Words" })).getByText("Too few samples yet.")).toBeVisible();
  expect(screen.queryByRole("table", { name: "Words" })).toBeNull();
});

it("Sorted by speed", async () => {
  answers.set(allTests("month"), { ...MONTH, letters: manyCombinations(9) });
  show();
  await figure("Speed");
  const letters = within(screen.getByRole("table", { name: "Letters" }));
  expect(rowsOf("Letters")).toHaveLength(8);
  expect(letters.getByRole("columnheader", { name: "Accuracy" })).toHaveAttribute("aria-sort", "ascending");

  await userEvent.click(letters.getByRole("button", { name: "Speed" }));

  expect(rowsOf("Letters")[0]).toBe("c880 %992 wpm");
  expect(letters.getByRole("columnheader", { name: "Speed" })).toHaveAttribute("aria-sort", "ascending");
  await userEvent.click(letters.getByRole("button", { name: "Speed" }));
  expect(rowsOf("Letters")[0]).toBe("c080 %1000 wpm");
  expect(letters.getByRole("columnheader", { name: "Speed" })).toHaveAttribute("aria-sort", "descending");
});

it("Combinations of three letters", async () => {
  show();
  await figure("Speed");

  await choose("3");

  expect(rowsOf("Combinations")).toEqual(["the82 %28 wpm", "ing88 %36 wpm"]);
  await choose("5");
  expect(within(screen.getByRole("region", { name: "Combinations" })).getByText("Too few samples yet.")).toBeVisible();
  expect(rowsOf("Letters")).toHaveLength(3);
});

it("More rows than fit", async () => {
  answers.set(allTests("month"), { ...MONTH, combinations: manyCombinations(300) });
  show();
  await figure("Speed");
  expect(rowsOf("Combinations")).toHaveLength(8);

  await press("Show 200 of 300");

  expect(rowsOf("Combinations")).toHaveLength(200);
  await press("Show fewer (200 of 300 shown)");
  expect(rowsOf("Combinations")).toHaveLength(8);
});

it("One combination, then back to the whole typing", async () => {
  answers.set(spotOf("month", "combinations", "the"), TH);
  show();
  await press("the");

  expect(await screen.findByRole("heading", { name: /^Speed ?the$/u })).toBeVisible();
  expect(await figure("Speed")).toHaveTextContent(/^Speed34wpm$/u);
  expect(await figure("Consistency")).toHaveTextContent(/^Consistency–%$/u);
  expect(screen.getByRole("button", { name: "the" })).toHaveAttribute("aria-pressed", "true");
  expect(chart()).toHaveAccessibleName("Speed");
  await userEvent.click(await figure("Accuracy"));
  expect(chart()).toHaveAccessibleName("Accuracy, Jun 3: 84 %");

  await press("Show everything");

  expect(await screen.findByRole("heading", { name: "Accuracy" })).toBeVisible();
  expect(await figure("Accuracy")).toHaveTextContent("94%");
  expect(screen.getByRole("button", { name: "the" })).toHaveAttribute("aria-pressed", "false");
});

it("Spot not typed in another period", async () => {
  answers.set(spotOf("month", "combinations", "the"), TH);
  answers.set(allTests("day"), MONTH);
  show();
  await press("the");
  await screen.findByRole("heading", { name: /^Speed ?the$/u });

  await choose("Day");

  expect(await screen.findByText("Nothing about the in this period.")).toBeVisible();
  expect(screen.queryByRole("img")).toBeNull();
  expect(screen.getByRole("table", { name: "Letters" })).toBeVisible();
  await choose("Month");
  expect(await figure("Accuracy")).toHaveTextContent("84%");
});

it("drops an answer that comes after a newer question", async () => {
  let answer: (response: Response) => void = vi.fn();
  fetching.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  show();
  await choose("Day");
  await screen.findByText("No tests in this period.");

  await act(async () => {
    answer(Response.json(MONTH));
    await Promise.resolve();
  });

  expect(screen.getByText("No tests in this period.")).toBeVisible();
  expect(screen.queryByText("168 tests")).toBeNull();
});

it("Keyboard of a period", async () => {
  answers.set(allTests("month"), { ...MONTH, letters: table(["r", 88, 35], ["b", 86]) });
  answers.set(allTests("month", "practice"), { ...MONTH, letters: table(["r", 70, 20]) });
  show();

  expect(await screen.findByRole("button", { name: "r: 88 %, 35 wpm" })).toHaveTextContent("r88 %");
  expect(rowsOf("Letters")).toContain("r88 %35 wpm");
  expect(screen.getByRole("button", { name: "b: 86 %" })).toBeVisible();
  await choose("Practice");
  expect(await screen.findByRole("button", { name: "r: 70 %, 20 wpm" })).toBeVisible();
  expect(screen.queryByRole("button", { name: "b: 86 %" })).toBeNull();
});

it("Letter picked on the keyboard", async () => {
  answers.set(spotOf("month", "letters", "r"), TH);
  show();
  await press(/^r: /u);

  expect(await screen.findByRole("heading", { name: /^Speed ?r$/u })).toBeVisible();
  expect(await figure("Speed")).toHaveTextContent(/^Speed34wpm$/u);
  expect(screen.getByRole("button", { name: /^r: /u })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("button", { name: "r" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("button", { name: /^b: /u })).toHaveAttribute("aria-pressed", "false");
});
