import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "./app";
import { PAGE_SETTINGS } from "./fake-page-settings";

const noRows = { count: 0, rows: [] };
const letters = [{ name: "r", right: 88, speed: 57 }];
const none = { state: "none", spots: [] };
const statistics = {
  tests: 3,
  now: { speed: 47, accuracy: 94, consistency: 72 },
  points: [],
  letters: { count: 1, rows: letters },
  combinations: noRows,
  words: noRows,
};
const weakSpots = {
  letters: none,
  combinations: none,
  words: none,
  symbols: none,
  mixed_up: [],
  keyboard_letters: letters,
};
const lesson = { name: "r", mix: false, state: "new" };
const course = { what: "letters", passed: 0, total: 1, parts: [{ id: "top-row", lessons: [lesson] }], next: lesson };
const SETTINGS = "/api/page-settings";

let keep: () => Promise<Response>;

function trainer(url: string): Response {
  if (url.startsWith("/api/statistics")) return Response.json(statistics);
  if (url.startsWith("/api/lessons")) return Response.json({ courses: [course] });
  if (url === "/api/timed-tests") return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url === SETTINGS) return Response.json({ ...PAGE_SETTINGS, enter_at_line_end: true });
  if (url.endsWith("/weak-spots")) return Response.json(weakSpots);
  if (url.endsWith("/finish")) return Response.json({ speed: 41, accuracy: 90, consistency: 70, speed_by_time: [] });
  if (url === "/api/version") return Response.json({ version: "0.1.0" });
  return new Response(null, { status: 204 });
}

const fetching = vi.fn((url: string, request?: RequestInit) =>
  url === SETTINGS && request?.method === "PUT" ? keep() : Promise.resolve(trainer(url)),
);
const sent = () =>
  fetching.mock.calls.filter(([, request]) => request?.method === "PUT").map(([, request]) => request?.body);

beforeEach(() => {
  keep = () => Promise.resolve(new Response(null, { status: 204 }));
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

const keyboard = () => screen.findByRole("combobox", { name: "Keyboard" });
const openPlace = (name: string) => userEvent.click(screen.getByRole("button", { name }));

/** Opens the statistics and picks Dactyl 3×5. */
async function pickDactyl() {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Statistics");
  await userEvent.selectOptions(await keyboard(), "Dactyl 3×5");
}

it("Same keyboard on both pages", async () => {
  await pickDactyl();
  await userEvent.click(screen.getByRole("radio", { name: "Colemak" }));

  await openPlace("Test");
  await screen.findByRole("timer");
  await userEvent.keyboard("t{Escape}");

  expect(await keyboard()).toHaveDisplayValue("Dactyl 3×5");
  expect(screen.getByRole("radio", { name: "Colemak" })).toBeChecked();
  expect(screen.getByRole("group", { name: "Left half" })).toBeVisible();
  expect(sent()).toEqual(['{"keyboard":"dactyl_3x5"}', '{"layout":"colemak"}']);
});

it("a choice that cannot be kept holds and tells why", async () => {
  keep = () => Promise.resolve(Response.json({ message: "the disk is full" }, { status: 500 }));
  await pickDactyl();

  expect(await screen.findByRole("alert")).toHaveTextContent("the disk is full");
  expect(await keyboard()).toHaveDisplayValue("Dactyl 3×5");
});

it("a choice is sent again when a silent trainer answers", async () => {
  keep = () => Promise.reject(new TypeError("failed"));
  await pickDactyl();
  expect(await screen.findByRole("alert")).toHaveTextContent("does not answer");
  expect(await keyboard()).toHaveDisplayValue("Dactyl 3×5");

  act(() => {
    keep = () => Promise.resolve(new Response(null, { status: 204 }));
  });

  await vi.waitFor(
    () => {
      expect(sent()).toEqual(['{"keyboard":"dactyl_3x5"}', '{"keyboard":"dactyl_3x5"}']);
    },
    { timeout: 4000 },
  );
  await vi.waitFor(() => {
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

it("Same layout on the keyboard", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Courses");
  await userEvent.click(await screen.findByRole("radio", { name: "Dvorak" }));
  expect(sent()).toEqual(['{"layout":"dvorak"}']);

  await openPlace("Statistics");

  expect(await screen.findByRole("group", { name: "Rows" })).toHaveTextContent(/^`1234567890\[\]⌫',\.pyfgc/u);
  expect(screen.getByRole("radio", { name: "Dvorak" })).toBeChecked();
});
