import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { TestReviewResponse } from "../../../shared/api";
import { ReviewScreen } from ".";

const NUMBERS = { mistakes: 2, corrected: 1, left: 1, erased: 1, seconds: 4.2, share: 7 };
const REVIEW: TestReviewResponse = {
  started_at: "2026-06-30T18:10:04.120+02:00",
  seconds: 60,
  speed: 48.6,
  accuracy: 95.2,
  corrections: NUMBERS,
  text: [
    { letters: "t", mark: "right" },
    { letters: "h", mark: "corrected" },
    { letters: "e ho", mark: "right" },
    { letters: "u", mark: "wrong" },
    { letters: "se", mark: "right" },
  ],
  mistakes: [
    { word: "the", at: 1, needed: "h", typed: "j", erased: 1, corrected: true },
    { word: "house", at: 2, needed: "u", typed: "i", erased: 0, corrected: false },
  ],
};

const fetching = vi.fn<(url: string) => Promise<Response>>();
const scrolling = vi.fn();
const onBack = vi.fn();

beforeEach(() => {
  vi.stubGlobal("fetch", fetching);
  vi.stubGlobal("scrollTo", scrolling);
  vi.stubGlobal("scrollY", 700);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

async function show(change: Partial<TestReviewResponse> = {}) {
  fetching.mockResolvedValue(Response.json({ ...REVIEW, ...change }));
  const shown = render(<ReviewScreen test="t1" back="All tests" onBack={onBack} />);
  await screen.findByRole("heading", { name: "Jun 30, 18:10" });
  return shown;
}

const number = (name: string) => screen.getByRole("group", { name });
const rows = () =>
  within(screen.getByRole("table", { name: "Mistakes" }))
    .getAllByRole("row")
    .slice(1);
const sortBy = (name: RegExp) => userEvent.click(screen.getByRole("button", { name }));
const firstWords = () => rows().map((row) => within(row).getAllByRole("cell")[0]?.textContent);

it("Three kinds of places", async () => {
  await show();

  const text = screen.getByRole("group", { name: "Typed text" });
  expect(text).toHaveTextContent("the house");
  expect(within(text).getByText("h")).toHaveClass("text-accent", "border-b-2");
  expect(within(text).getByText("u")).toHaveClass("text-danger", "border-b-2");
  expect(within(text).getByText("e ho")).not.toHaveClass("border-b-2");
  expect(screen.getByText("1 min · 49 wpm · 95 %")).toBeVisible();
  expect(fetching.mock.calls.map(([url]) => url)).toEqual(["/api/tests/t1/review"]);
});

it("Corrected mistake", async () => {
  await show({
    mistakes: [{ word: "through", at: 3, needed: "o", typed: "p", erased: 1, corrected: true }],
  });

  expect(rows().map(({ textContent }) => textContent)).toEqual(["througho→p1Corrected"]);
  const [word] = within(screen.getByRole("table")).getAllByText("o");
  expect(word).toHaveClass("text-accent");
});

it("shows a place left wrong, several letters, a space and Enter", async () => {
  await show({
    mistakes: [
      { word: "house", at: 3, needed: "se ", typed: "es ", erased: 0, corrected: false },
      { word: "the", at: 3, needed: "↵", typed: " ", erased: 0, corrected: false },
    ],
  });

  expect(rows().map(({ textContent }) => textContent)).toEqual([
    "house␣se space→es space0Left wrong",
    "the↵Enter→space0Left wrong",
  ]);
  expect(screen.getByText("se␣")).toHaveClass("text-danger");
});

it("No mistakes", async () => {
  await show({ corrections: { ...NUMBERS, mistakes: 0, corrected: 0, left: 0, erased: 2 }, mistakes: [] });

  expect(screen.getByText("No mistakes in this test.")).toBeVisible();
  expect(screen.queryByRole("table")).toBeNull();
  expect(number("Erased letters")).toHaveTextContent("2");
});

it("Numbers of one test", async () => {
  await show({ corrections: { ...NUMBERS, mistakes: 5, corrected: 4, left: 1, erased: 7 } });

  expect(number("Mistakes")).toHaveTextContent(/^Mistakes5$/u);
  expect(number("Corrected")).toHaveTextContent(/^Corrected4$/u);
  expect(number("Left wrong")).toHaveTextContent(/^Left wrong1$/u);
  expect(number("Erased letters")).toHaveTextContent(/^Erased letters7$/u);
  expect(number("Time on corrections")).toHaveTextContent(/^Time on corrections4 s$/u);
});

it("sorts the mistakes by every column", async () => {
  await show();
  expect(firstWords()).toEqual(["the", "house"]);

  await sortBy(/^Word/u);
  expect(firstWords()).toEqual(["house", "the"]);
  await sortBy(/^Needed → typed/u);
  expect(firstWords()).toEqual(["the", "house"]);
  await sortBy(/^Erased letters/u);
  expect(firstWords()).toEqual(["house", "the"]);
  await sortBy(/^End/u);
  expect(firstWords()).toEqual(["house", "the"]);
  await sortBy(/^End/u);
  expect(firstWords()).toEqual(["the", "house"]);
});

it.each([
  { trainer: "is silent", answer: () => Promise.reject(new TypeError("failed")) },
  { trainer: "cannot read", answer: () => Promise.resolve(Response.json({ message: "no" }, { status: 500 })) },
])("Review cannot be loaded: the trainer $trainer", async ({ answer }) => {
  fetching.mockImplementation(answer);
  render(<ReviewScreen test="t1" back="Results" onBack={onBack} />);

  expect(await screen.findByText("The test could not be loaded.")).toBeVisible();
  await userEvent.click(screen.getByRole("button", { name: "← Results" }));
  expect(onBack).toHaveBeenCalledOnce();
});

it("starts at its top and leaves the screen before it where it was", async () => {
  const { unmount } = await show();
  expect(scrolling).toHaveBeenLastCalledWith(0, 0);

  unmount();

  expect(scrolling).toHaveBeenLastCalledWith(0, 700);
});
