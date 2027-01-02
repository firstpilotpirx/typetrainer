import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { LessonListResponse, LessonResponse, ResultsResponse, TrainedMistakeResponse } from "../shared/api";
import { App } from "./app";

const LESSONS = "/api/lessons";
const ID = "2".repeat(32);
const lesson = (name: string, state: LessonResponse["state"] = "new"): LessonResponse => ({ name, state, mix: false });
const courses = (b: LessonResponse["state"]): LessonListResponse => ({
  courses: [
    {
      what: "letters",
      passed: b === "passed" ? 1 : 0,
      total: 2,
      parts: [{ id: "bottom-row", lessons: [lesson("b", b), lesson("x")] }],
      next: b === "passed" ? lesson("x") : lesson("b", b),
    },
    { what: "combinations", passed: 0, total: 1, parts: [{ id: "2", lessons: [lesson("th")] }], next: lesson("th") },
  ],
});
/** The letters of a user who passed "t" in Colemak. */
const COLEMAK: LessonListResponse = {
  courses: [
    {
      what: "letters",
      passed: 1,
      total: 4,
      parts: [
        { id: "home-row", lessons: [lesson("t", "passed"), lesson("n")] },
        { id: "bottom-row", lessons: [lesson("x"), lesson("b")] },
      ],
      next: lesson("n"),
    },
  ],
};
const spot = (name: string, what: string) => ({ name, what, group: "all", right: 84_000 });
const none = { state: "none", spots: [] };
const weakSpots = {
  letters: none,
  combinations: { state: "found", spots: [spot("th", "combinations")] },
  words: { state: "found", spots: [spot("through", "words")] },
  symbols: none,
  mixed_up: [],
  keyboard_letters: [{ name: "b", right: 90 }],
};

let listed: LessonListResponse;
let trained: TrainedMistakeResponse[];

function trainer(url: string, method?: string): Response {
  if (url === LESSONS && method === "POST") {
    const line = { what: "letters", name: "b", step: "keys", words: ["bn"] };
    const spots = [{ what: "letters", name: "b" }];
    return Response.json({ id: ID, seconds: 3600, spots, lines: [line, line, line], lesson: { capitals: false } });
  }
  if (url.startsWith(`${LESSONS}?`)) return Response.json(url.endsWith("=colemak") ? COLEMAK : listed);
  if (url === "/api/timed-tests") return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url === "/api/page-settings")
    return Response.json({ enter_at_line_end: false, keyboard: "standard", layout: "qwerty" });
  if (url.endsWith("/weak-spots")) return Response.json(weakSpots);
  if (url.endsWith("/lines"))
    return Response.json({ done: true, line: { what: "letters", name: "b", step: "keys", words: ["bn"] } });
  if (url.endsWith("/finish")) {
    const results: ResultsResponse = { speed: 40, accuracy: 90, consistency: 70, speed_by_time: [] };
    return Response.json(url.includes(ID) ? { ...results, trained } : results);
  }
  return new Response(null, { status: 204 });
}

const fetching = vi.fn((url: string, request?: RequestInit) => Promise.resolve(trainer(url, request?.method)));
const started = () =>
  fetching.mock.calls
    .filter(([url, request]) => url === LESSONS && request?.method === "POST")
    .map(([, request]) => request?.body);

beforeEach(() => {
  listed = courses("new");
  trained = [
    { what: "letters", name: "b", first_right: 90_000, last_right: 97_000, step: "words", passed: false } as const,
  ];
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

const click = async (name: string | RegExp) => {
  await userEvent.click(await screen.findByRole("button", { name }));
};
const isMarked = (name: string) => screen.getByRole("button", { name }).getAttribute("aria-current") === "page";

async function openCourses() {
  render(<App />);
  await screen.findByRole("timer");
  await click("Courses");
}

/** Types and stops a test, so that its report is shown. */
async function openReport() {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("t{Escape}");
}

it("Places", async () => {
  render(<App />);
  await screen.findByRole("timer");

  const places = [...screen.getByRole("navigation", { name: "Places" }).querySelectorAll("button")];
  expect(places.map(({ textContent }) => textContent)).toEqual(["Test", "Courses", "Repeat", "Statistics"]);
});

it("Place of a lesson", async () => {
  await openCourses();
  await click("b, new");

  expect(await screen.findByText("Lesson: b")).toBeVisible();
  expect(screen.getByRole("timer", { name: "Time passed" })).toHaveTextContent("0");
  expect(document.body).toHaveFocus();
  expect(isMarked("Courses")).toBe(true);
  await userEvent.keyboard("b{Escape}");
  expect(await screen.findByText("Stopped at Words")).toBeVisible();
  expect(screen.getAllByRole("button", { name: "Courses" })[0]).toHaveAttribute("aria-current", "page");
});

it("Next lesson from the results", async () => {
  await openCourses();
  await click("Continue: b");
  await screen.findByText("Lesson: b");
  listed = courses("passed");

  await userEvent.keyboard("bn ");

  await click("Next lesson: x");
  expect(await screen.findByText("Lesson: x")).toBeVisible();
  expect(started()).toEqual([
    '{"what":"letters","items":["b"],"capitals":false,"layout":"qwerty"}',
    '{"what":"letters","items":["x"],"capitals":false,"layout":"qwerty"}',
  ]);
});

it("Again: the capitals stay as they were chosen", async () => {
  await openCourses();
  await userEvent.click(await screen.findByRole("switch", { name: "Capitals" }));
  await click("b, new");
  await screen.findByText("Lesson: b");
  await userEvent.keyboard("b{Escape}");

  await click(/^Again/u);

  expect(await screen.findByText("Lesson: b")).toBeVisible();
  const withCapitals = '{"what":"letters","items":["b"],"capitals":true,"layout":"qwerty"}';
  expect(started()).toEqual([withCapitals, withCapitals]);
});

it("Back to the courses: the course of the lesson with its new state", async () => {
  await openReport();
  await click("Practise th");
  await screen.findByText("Lesson: th");
  await userEvent.keyboard("b{Escape}");
  await screen.findByText("Stopped at Words");

  await userEvent.click(screen.getAllByRole("button", { name: "Courses" })[1] ?? document.body);

  expect(await screen.findByRole("button", { name: "N-grams, 0 of 1 passed" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.queryByText("Stopped at Words")).toBeNull();
  listed = courses("passed");
  await click("Letters, 0 of 2 passed");
  await click("Repeat");
  await click("Courses");
  expect(await screen.findByRole("button", { name: "b, ✓ passed" })).toBeVisible();
});

it.each([
  [
    "One spot of the report",
    "Practise th",
    '{"what":"combinations","items":["th"],"capitals":false,"layout":"qwerty"}',
  ],
  [
    "a word of the report",
    "Practise through",
    '{"what":"words","items":["through"],"capitals":false,"layout":"qwerty"}',
  ],
  ["Practice from the keyboard", /^B\b/iu, '{"what":"letters","items":["b"],"capitals":false,"layout":"qwerty"}'],
])("%s", async (_, name, wish) => {
  await openReport();
  await screen.findByRole("heading", { name: "Keyboard" });

  await click(name);

  expect(await screen.findByText(/^Lesson: /u)).toBeVisible();
  expect(screen.getByRole("timer", { name: "Time passed" })).toHaveTextContent("0");
  expect(isMarked("Courses")).toBe(true);
  expect(started()).toEqual([wish]);
});

it("the picked lessons go when they are started", async () => {
  await openCourses();
  await userEvent.click(await screen.findByRole("switch", { name: "Pick several" }));
  await click("b, new");
  await click("x, new");
  await click("Start 2 lessons");
  expect(await screen.findByText("Lesson: b x")).toBeVisible();

  await click("Courses");

  expect(await screen.findByRole("switch", { name: "Pick several" })).not.toBeChecked();
});

const pickColemak = async () => {
  await userEvent.click(await screen.findByRole("radio", { name: "Colemak" }));
  await screen.findByRole("group", { name: "Home row" });
};

it("Colemak picked: its rows, its count and a lesson in it", async () => {
  await openCourses();
  expect(await screen.findByRole("radio", { name: "QWERTY" })).toBeChecked();
  expect(screen.queryByRole("group", { name: "Home row" })).toBeNull();

  await pickColemak();

  expect(screen.getByRole("button", { name: "Letters, 1 of 4 passed" })).toBeVisible();
  expect(screen.getByRole("button", { name: "t, ✓ passed" })).toBeVisible();
  await click("Continue: n");
  await screen.findByText("Lesson: n");
  expect(started()).toEqual(['{"what":"letters","items":["n"],"capitals":false,"layout":"colemak"}']);
});

it("Several picked before the layout changes", async () => {
  await openCourses();
  await userEvent.click(await screen.findByRole("switch", { name: "Pick several" }));
  await click("x, new");
  await click("b, new");

  await pickColemak();

  for (const name of ["x, new", "b, new"])
    expect(screen.getByRole("button", { name })).toHaveAttribute("aria-pressed", "true");
  await click("Start 2 lessons");
  await screen.findByText("Lesson: x b");
  expect(started()).toEqual(['{"what":"letters","items":["x","b"],"capitals":false,"layout":"colemak"}']);
});
