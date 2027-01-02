import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StartLessonRequest } from "../shared/api";
import { App } from "./app";

const TEST = "0".repeat(32);
const LESSON = "2".repeat(32);
const PRACTICE = "3".repeat(32);
const ASKED_MS = 2000;
const MINUTE_MS = 60_000;
const corrections = { mistakes: 0, corrected: 0, left: 0, erased: 0, seconds: 0, share: 0 };
const numbers = { started_at: "2026-06-30T18:10:00.000+02:00", seconds: 60, speed: 47, accuracy: 94 };
const noRows = { count: 0, rows: [] };
const figures = { speed: 47, accuracy: 94, consistency: 72 };
const point = { from: "2026-06-01", slot: "two_days", ...figures };
const statistics = { tests: 3, now: figures, points: [point], letters: noRows, combinations: noRows, words: noRows };
const none = { state: "none", spots: [] };
const weakSpots = {
  ...{ letters: none, combinations: none, words: none, symbols: none },
  ...{ mixed_up: [], keyboard_letters: [] },
};
const noMistakes = { state: "none", mistakes: [] };
const bMistaken = { state: "found", mistakes: [{ what: "letters", name: "b", right: 90_000 }] };
const mistakes = {
  ...{ all: noMistakes, letters: bMistaken, combinations: noMistakes },
  ...{ words: noMistakes, numbers: noMistakes, symbols: noMistakes },
};
const b = { name: "b", state: "new", mix: false };
const course = { what: "letters", passed: 0, total: 1, parts: [{ id: "bottom-row", lessons: [b] }], next: b };
const th = { ...b, name: "th" };
const pairs = { what: "combinations", passed: 0, total: 1, parts: [{ id: "2", lessons: [th] }], next: th };
const line = { what: "letters", name: "b", step: "keys", words: ["bn"] };
const lesson = {
  ...{ id: LESSON, seconds: 3600, spots: [{ what: "letters", name: "b" }] },
  ...{ lines: [line, line, line], lesson: { capitals: false } },
};

const practice = { id: PRACTICE, seconds: 300, spots: lesson.spots, lines: lesson.lines };

let version: string | undefined;

const answers: readonly (readonly [RegExp, () => unknown])[] = [
  [/^GET .*status$/u, () => ({ name: "typetrainer", version, typing: false })],
  [/review$/u, () => ({ ...numbers, corrections, text: [{ letters: "the", mark: "right" }], mistakes: [] })],
  [/statistics\/tests/u, () => ({ count: 1, corrections, rows: [{ ...numbers, test: TEST, mistakes: 0, left: 0 }] })],
  [/api\/statistics/u, () => statistics],
  [/timed-tests$/u, () => ({ id: TEST, seconds: 60, words: ["their", "house"] })],
  [/page-settings$/u, () => ({ enter_at_line_end: false, keyboard: "standard", layout: "qwerty" })],
  [/finish$/u, () => ({ speed: 41.6, accuracy: 90.9, consistency: 70.2, speed_by_time: [] })],
  [/weak-spots$/u, () => weakSpots],
  [/^GET .*mistake-practice$/u, () => mistakes],
  [/^POST .*mistake-practice$/u, () => practice],
  [/^GET .*lessons$/u, () => ({ courses: [course, pairs] })],
  [/^POST .*lessons$/u, () => lesson],
];

const fetching = vi.fn((url: string, request?: RequestInit) => {
  if (version === undefined) return Promise.reject(new TypeError("failed"));
  const call = `${request?.method ?? "GET"} ${url}`;
  const found = answers.find(([path]) => path.test(call));
  return Promise.resolve(found ? Response.json(found[1]()) : new Response(null, { status: 204 }));
});
const reload = vi.fn();
const bodies = (part: string) =>
  fetching.mock.calls
    .filter(([url, request]) => url.endsWith(part) && request?.method === "POST")
    .flatMap(([, request]) => (typeof request?.body === "string" ? [request.body] : []));

const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const press = async (name: string | RegExp) => userEvent.click(await screen.findByRole("button", { name }));
const choose = async (name: string) => userEvent.click(await screen.findByRole("radio", { name }));
const marked = (name: string) => screen.getByRole("button", { name }).getAttribute("aria-current");

beforeEach(() => {
  version = "0.1.0";
  vi.useFakeTimers({ shouldAdvanceTime: true });
  vi.stubGlobal("fetch", fetching);
  vi.stubGlobal("scrollTo", vi.fn());
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
  sessionStorage.clear();
});

/** The page with its first test, when the trainer told its version. */
async function openPage() {
  const page = render(<App reload={reload} />);
  await screen.findByRole("timer");
  await pass(ASKED_MS);
  return page;
}

async function release() {
  version = "0.2.0";
  await pass(ASKED_MS);
}

it("Nothing under way", async () => {
  await openPage();
  expect(reload).not.toHaveBeenCalled();

  await release();

  expect(reload).toHaveBeenCalledOnce();
});

it("Test under way", async () => {
  await openPage();
  await userEvent.keyboard("the");
  await release();
  await pass(5 * ASKED_MS);
  await userEvent.keyboard("i{Escape}");

  expect(await screen.findByRole("group", { name: "Speed" })).toBeVisible();
  expect(reload).not.toHaveBeenCalled();
  for (const typed of ["t", "h", "e", "i"]) expect(bodies("/keys").join("")).toContain(`"typed":"${typed}"`);
  await press(/New test/u);
  await pass(ASKED_MS);
  expect(reload).toHaveBeenCalledOnce();
});

async function openResults() {
  await openPage();
  await userEvent.keyboard("the{Escape}");
  await screen.findByRole("group", { name: "Speed" });
}

it("Results on the screen: the user leaves them", async () => {
  await openResults();
  await release();
  expect(reload).not.toHaveBeenCalled();

  await press("Statistics");

  expect(reload).toHaveBeenCalledOnce();
});

it("Results on the screen: nothing is touched for a minute", async () => {
  await openResults();
  await release();
  await pass(MINUTE_MS / 2);
  await userEvent.keyboard("{Shift}");
  await pass(MINUTE_MS - 2 * ASKED_MS);
  expect(reload).not.toHaveBeenCalled();

  await pass(3 * ASKED_MS);

  expect(reload).toHaveBeenCalledOnce();
});

it("Results on the screen: they came after a minute without a touch", async () => {
  await openPage();
  await userEvent.keyboard("t");
  await release();
  await pass(MINUTE_MS);
  expect(await screen.findByRole("group", { name: "Speed" })).toBeVisible();
  expect(reload).not.toHaveBeenCalled();

  await pass(MINUTE_MS);

  expect(reload).toHaveBeenCalledOnce();
});

it("Results on the screen: a review in Statistics", async () => {
  await openPage();
  await press("Statistics");
  await choose("History");
  await press("Jun 30, 18:10");
  await release();
  await pass(MINUTE_MS / 2);
  expect(reload).not.toHaveBeenCalled();

  await pass(MINUTE_MS / 2);

  expect(reload).toHaveBeenCalledOnce();
});

it("Same version again", async () => {
  await openPage();
  version = undefined;
  await pass(ASKED_MS);
  expect(screen.getByRole("alert")).toHaveTextContent("does not answer");
  version = "0.1.0";
  await pass(2 * ASKED_MS);

  expect(screen.queryByRole("alert")).toBeNull();
  expect(reload).not.toHaveBeenCalled();
});

it("waits while the new version does not answer", async () => {
  await openResults();
  await release();
  version = undefined;
  await pass(2 * MINUTE_MS);
  expect(reload).not.toHaveBeenCalled();

  await release();

  expect(reload).toHaveBeenCalledOnce();
});

/** Opens the page again as the browser does when the page loads itself. */
async function loadNewVersion(page: Awaited<ReturnType<typeof openPage>>) {
  await release();
  expect(reload).toHaveBeenCalledOnce();
  page.unmount();
  fetching.mockClear();
  render(<App reload={reload} />);
  await pass(2 * ASKED_MS);
  expect(reload).toHaveBeenCalledOnce();
  expect(sessionStorage).toHaveLength(0);
}

it("Same place after the reload: a test with the chosen length", async () => {
  const page = await openPage();
  await choose("2 min");

  await loadNewVersion(page);

  expect(screen.getByRole("radio", { name: "2 min" })).toBeChecked();
  expect(bodies("/timed-tests")).toEqual(['{"seconds":120}']);
});

it("Same place after the reload: a lesson that is not begun", async () => {
  const page = await openPage();
  await press("Courses");
  await userEvent.click(await screen.findByRole("switch", { name: "Capitals" }));
  await press("b, new");
  await screen.findByText("Lesson: b");

  await loadNewVersion(page);

  expect(screen.getByText("Lesson: b")).toBeVisible();
  expect(marked("Courses")).toBe("page");
  expect(bodies("/lessons").map((body) => StartLessonRequest.parse(JSON.parse(body)))).toEqual([
    { what: "letters", items: ["b"], capitals: true },
  ]);
  expect(bodies("/timed-tests")).toEqual([]);
});

it("Same place after the reload: a practice with the chosen length", async () => {
  const page = await openPage();
  await press("Repeat");
  await choose("Letters");
  await press("Start");
  await screen.findByText("Practice: b");
  await choose("2 min");

  await loadNewVersion(page);

  expect(screen.getByText("Practice: b")).toBeVisible();
  expect(marked("Repeat")).toBe("page");
  expect(bodies("/mistake-practice")).toEqual(['{"seconds":120,"of":"letters"}']);
  expect(bodies("/timed-tests")).toEqual([]);
});

it("Same place after the reload: the course with its choices, and the kind in Repeat", async () => {
  const page = await openPage();
  await press("Repeat");
  await choose("Symbols");
  await press("Courses");
  await press(/^Combinations,/u);
  await userEvent.click(screen.getByRole("switch", { name: "Capitals" }));
  await userEvent.click(screen.getByRole("switch", { name: "Pick several" }));
  await press("th, new");

  await loadNewVersion(page);

  expect(marked("Courses")).toBe("page");
  expect(screen.getByRole("button", { name: /^Combinations,/u })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("switch", { name: "Capitals" })).toBeChecked();
  expect(screen.getByRole("button", { name: "Start 1 lesson" })).toBeVisible();
  await press("Repeat");
  expect(screen.getByRole("radio", { name: "Symbols" })).toBeChecked();
});

it("Same place after the reload: the choices in Statistics", async () => {
  const page = await openPage();
  await press("Statistics");
  await choose("Year");
  await choose("Practice");
  await press(/^Accuracy ?94/u);

  await loadNewVersion(page);

  expect(marked("Statistics")).toBe("page");
  expect(screen.getByRole("radio", { name: "Year" })).toBeChecked();
  expect(screen.getByRole("radio", { name: "Practice" })).toBeChecked();
  expect(screen.getByRole("heading", { name: "Accuracy" })).toBeVisible();
});
