import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StartLessonRequest } from "../shared/api";
import { App } from "./app";
import { PAGE_SETTINGS } from "./fake-page-settings";

const SETTINGS = "/api/page-settings";
const LESSONS = "/api/lessons";
const mix = { name: "home-row", mix: true, state: "new" };
const course = { what: "letters", passed: 0, total: 1, parts: [{ id: "home-row", lessons: [mix] }], next: mix };
const none = { state: "none", mistakes: [] };
const found = { state: "found", mistakes: [{ what: "letters", name: "t", right: 84_000 }] };
const mistakes = { all: found, letters: found, combinations: none, words: none, numbers: none, symbols: none };
const noRows = { count: 0, rows: [] };
const statistics = {
  tests: 3,
  now: { speed: 47, accuracy: 94, consistency: 72 },
  points: [],
  letters: { count: 1, rows: [{ name: "r", right: 88, speed: 57 }] },
  combinations: noRows,
  words: noRows,
};

let settings: Record<string, unknown>;
let words: readonly string[];

/** A text that trains a letter; its words tell the layout. */
function stepsIn(layout = "qwerty") {
  const line = { what: "letters", name: "t", step: "keys", words: [layout === "qwerty" ? "their" : "tone"] };
  return { id: "1".repeat(32), seconds: 300, spots: [{ what: "letters", name: "t" }], lines: [line, line, line] };
}

function trainer(url: string, request?: RequestInit): Response {
  const isStart = request?.method === "POST";
  if (url === SETTINGS && request?.method !== "PUT") return Response.json(settings);
  if (url === "/api/timed-tests") return Response.json({ id: "0".repeat(32), seconds: 60, words });
  if (url === LESSONS && typeof request?.body === "string") {
    const { layout } = StartLessonRequest.parse(JSON.parse(request.body));
    return Response.json({ ...stepsIn(layout), seconds: 3600, lesson: { capitals: false, mix: "home-row" } });
  }
  if (url.startsWith(LESSONS)) return Response.json({ courses: [course] });
  if (url === "/api/mistake-practice") return Response.json(isStart ? stepsIn() : mistakes);
  if (url.startsWith("/api/statistics")) return Response.json(statistics);
  if (url === "/api/version") return Response.json({ version: "0.1.0" });
  return new Response(null, { status: 204 });
}

const fetching = vi.fn((url: string, request?: RequestInit) => Promise.resolve(trainer(url, request)));
/** What was sent to a call of the trainer, in order. */
const sent = (path: string, method: string) =>
  fetching.mock.calls
    .filter(([url, request]) => url === path && request?.method === method)
    .map(([, request]) => request?.body);

beforeEach(() => {
  settings = PAGE_SETTINGS;
  words = ["their", "house"];
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

const click = async (name: string) => {
  await userEvent.click(await screen.findByRole("button", { name }));
};
const keyboardSwitch = () => screen.getByRole("switch", { name: "Keyboard" });
const turnOn = () => userEvent.click(keyboardSwitch());
const picture = () => screen.getByRole("region", { name: "Keyboard" });
const noPicture = () => screen.queryByRole("region", { name: "Keyboard" }) === null;
const text = () => screen.getByRole("group", { name: "Text to type" });
const looks = (count: number) =>
  [...text().querySelectorAll("[data-look]")].slice(0, count).map((letter) => letter.getAttribute("data-look"));
const signsOf = (keys: Iterable<Element>) => Array.from(keys, ({ textContent }) => textContent);
const nextKeys = () => signsOf(picture().querySelectorAll("[aria-current]"));
const heldKeys = (as: "right" | "wrong") => signsOf(picture().querySelectorAll(`[data-held=${as}]`));
const keyboardList = () => screen.getByRole("combobox", { name: "Keyboard" });

async function openTest() {
  render(<App />);
  await screen.findByRole("timer");
}

async function openLesson() {
  await openTest();
  await click("Courses");
  await click("Continue: home row mix");
  await screen.findByText("Lesson: home row mix");
}

/** A test of these words with the keyboard on. */
async function openWithKeyboard(...typed: readonly string[]) {
  words = typed;
  settings = { ...settings, keyboard_in_tests: true };
  await openTest();
  await screen.findByRole("region", { name: "Keyboard" });
}

it("Keyboard turned on in a lesson", async () => {
  settings = { ...PAGE_SETTINGS, keyboard_shape: "totem", layout: "colemak" };
  await openLesson();

  await turnOn();

  expect(within(picture()).getByRole("group", { name: "Left half" })).toHaveTextContent(/^qwfpg/u);
  expect(picture().querySelectorAll("span")).toHaveLength(38);
  expect(text().compareDocumentPosition(picture())).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  expect(keyboardSwitch()).toBeChecked();
  expect(document.body).toHaveFocus();
  expect(sent(SETTINGS, "PUT")).toEqual(['{"keyboard_in_lessons":true}']);
});

it("Keyboard off at first", async () => {
  await openTest();
  expect(keyboardSwitch()).not.toBeChecked();
  expect(noPicture()).toBe(true);

  await click("Courses");
  await click("Continue: home row mix");
  await screen.findByText("Lesson: home row mix");

  expect(keyboardSwitch()).not.toBeChecked();
  expect(noPicture()).toBe(true);
});

it("Turned on while typing", async () => {
  await openLesson();
  await userEvent.keyboard("tr");

  await turnOn();

  expect(nextKeys()).toEqual(["e"]);
  expect(looks(3)).toEqual(["right", "wrong", "current"]);
  await userEvent.keyboard("e");
  expect(looks(4)).toEqual(["right", "wrong", "right", "current"]);
});

it("One choice for lessons and Repeat", async () => {
  await openLesson();
  await turnOn();

  await click("Repeat");
  await waitFor(() => {
    expect(screen.getByRole("button", { name: "Start" })).toBeEnabled();
  });
  await click("Start");

  await screen.findByRole("timer");
  expect(picture()).toBeVisible();
});

it("Tests have their own choice", async () => {
  await openLesson();
  await turnOn();

  await click("Test");
  await screen.findByRole("timer", { name: "Time left" });

  expect(noPicture()).toBe(true);
  expect(keyboardSwitch()).not.toBeChecked();
});

it("Chosen in a lesson", async () => {
  await openLesson();
  await turnOn();
  const before = text().textContent;

  await userEvent.selectOptions(keyboardList(), "Corne 3×6");

  expect(picture().querySelectorAll("span")).toHaveLength(42);
  expect(text()).toHaveTextContent(before.trim());
  expect(sent(LESSONS, "POST")).toHaveLength(1);
  await click("Statistics");
  await screen.findByRole("region", { name: "Keyboard" });
  expect(keyboardList()).toHaveDisplayValue("Corne 3×6");
});

it("Layout picked in a mix of letters", async () => {
  await openLesson();
  await turnOn();

  await userEvent.click(screen.getByRole("radio", { name: "Colemak" }));

  await waitFor(() => {
    expect(text()).toHaveTextContent(/^tone/u);
  });
  expect(within(picture()).getByText("↵").previousElementSibling).toHaveTextContent("'");
  expect(within(picture()).getByRole("group")).toHaveTextContent(/qwfpgjluy;/u);
  const wish = '{"what":"letters","mix":"home-row","capitals":false,"layout":';
  expect(sent(LESSONS, "POST")).toEqual([`${wish}"qwerty"}`, `${wish}"colemak"}`]);
});

it("Layout picked in a test", async () => {
  await openWithKeyboard("their", "house");

  await userEvent.click(screen.getByRole("radio", { name: "Colemak" }));

  expect(within(picture()).getByRole("group")).toHaveTextContent(/qwfpgjluy;/u);
  expect(text()).toHaveTextContent("their house");
  expect(sent("/api/timed-tests", "POST")).toHaveLength(1);
});

it("Typing right after a choice", async () => {
  await openWithKeyboard("the");
  await userEvent.selectOptions(keyboardList(), "Totem");
  expect(document.body).toHaveFocus();
  await userEvent.click(screen.getByRole("radio", { name: "Dvorak" }));
  expect(document.body).toHaveFocus();

  await userEvent.keyboard("t");

  expect(looks(2)).toEqual(["right", "current"]);
  expect(picture().querySelectorAll("span")).toHaveLength(38);
});

it("No choice while typing", async () => {
  await openWithKeyboard("the");
  expect(keyboardList()).toBeVisible();

  await userEvent.keyboard("t");

  expect(picture()).toBeVisible();
  expect(screen.queryByRole("combobox")).toBeNull();
  expect(screen.queryByRole("radiogroup", { name: "Layout" })).toBeNull();
  expect(screen.getAllByRole("switch")).toEqual([keyboardSwitch()]);
});

it("Next letter", async () => {
  await openWithKeyboard("their");
  expect(nextKeys()).toEqual(["t"]);

  await userEvent.keyboard("t");

  expect(nextKeys()).toEqual(["h"]);
});

it.each([
  ["Capital letter", "Bird", ["b", "⇧"]],
  ["Symbol with Shift", "?", ["⇧", "/"]],
])("%s", async (_, word, keys) => {
  await openWithKeyboard(word);

  expect(nextKeys()).toEqual(keys);
});

it("Space is next", async () => {
  await openWithKeyboard("a", "b");

  await userEvent.keyboard("a");

  expect(nextKeys()).toEqual(["␣"]);
});

it("Sign without a key", async () => {
  settings = { ...PAGE_SETTINGS, keyboard_shape: "totem" };
  await openWithKeyboard("7");

  expect(nextKeys()).toEqual([]);
  expect(within(picture()).getByRole("paragraph")).toHaveTextContent("This keyboard has no key for “7”.");
});

it("a pressed key is marked until its release or until the page is left", async () => {
  await openWithKeyboard("their");
  await userEvent.keyboard("{t>}{x>}");
  expect([heldKeys("right"), heldKeys("wrong")]).toEqual([["t"], ["x"]]);
  fireEvent.keyUp(document.body, { key: "t", code: "KeyT" });
  expect([heldKeys("right"), heldKeys("wrong")]).toEqual([[], ["x"]]);

  fireEvent.blur(globalThis.window);

  expect(heldKeys("wrong")).toEqual([]);
});
