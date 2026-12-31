import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StartMistakePracticeRequest } from "../shared/api";
import { App } from "./app";

const results = { speed: 41.6, accuracy: 90.9, consistency: 70.2, speed_by_time: [{ second: 5, speed: 40 }] };

const group = (id: string, items: string[]) => ({ id, items, available: true });
const practice = {
  letters: [group("all", ["a", "s", "r"]), group("home-row", ["a", "s"])],
  combinations: [group("2", ["th"])],
  words: [group("all", [])],
  numbers: [group("all", ["1"])],
  symbols: [group("all", ["("])],
};

const spot = (name: string, what: string, group: string) => ({ name, what, group, right: 84_000 });
const none = { state: "none", spots: [] };
const weakSpots = {
  letters: { state: "found", spots: [spot("r", "letters", "all")] },
  combinations: { state: "found", spots: [spot("th", "combinations", "2"), spot("ou", "combinations", "2")] },
  words: none,
  symbols: none,
  mixed_up: [],
  keyboard_letters: [],
};
const mistakeList = (...names: string[]) => ({
  state: names.length > 0 ? "found" : "none",
  mistakes: names.map((name) => ({ what: "letters", name, right: 84_000 })),
});
const mistakes = {
  all: mistakeList("r"),
  letters: mistakeList("r"),
  combinations: mistakeList(),
  words: mistakeList(),
  numbers: mistakeList(),
  symbols: mistakeList(),
};
/** Practice of the asked spots, or of the worst letter. */
function stepsOf(body: unknown) {
  const wish = StartMistakePracticeRequest.parse(typeof body === "string" ? JSON.parse(body) : body);
  const spots = wish.spots ?? [{ what: "letters", name: "r" } as const];
  const [first] = spots;
  const lines = ["re", "or", "er"].map((word) => ({ ...first, step: "keys", words: [word] }));
  return { id: "1".repeat(32), seconds: wish.seconds, spots, lines };
}

const startBodies = () =>
  fetching.mock.calls.filter(([url]) => url === "/api/timed-tests").map(([, request]) => request?.body);
const stepBodies = () =>
  fetching.mock.calls
    .filter(([url, request]) => url === "/api/mistake-practice" && request?.method === "POST")
    .map(([, request]) => request?.body);
const openPlace = (name: string) => userEvent.click(screen.getByRole("button", { name }));

function trainer(url: string, request?: RequestInit): Response {
  if (url === "/api/page-settings") {
    return request?.method === "PUT"
      ? new Response(null, { status: 204 })
      : Response.json({ enter_at_line_end: false, keyboard: "standard", layout: "qwerty" });
  }
  if (url === "/api/timed-tests") return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url === "/api/practice") return Response.json(practice);
  if (url === "/api/mistake-practice")
    return Response.json(request?.method === "POST" ? stepsOf(request.body) : mistakes);
  if (url.endsWith("/weak-spots")) return Response.json(weakSpots);
  if (url.endsWith("/finish")) return Response.json(url.includes("111") ? { ...results, trained: [] } : results);
  if (url.endsWith("/keys")) return new Response(null, { status: 204 });
  return Response.json({ name: "typetrainer", version: "0.1.0" });
}

const fetching = vi.fn<(url: string, request?: RequestInit) => Promise<Response>>((url, request) =>
  Promise.resolve(trainer(url, request)),
);

beforeEach(() => {
  vi.stubGlobal("fetch", fetching);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockClear();
});

it("goes from the test to its results and to a new test", async () => {
  render(<App />);
  expect(await screen.findByRole("group", { name: "Text to type" })).toHaveTextContent("their house");

  await userEvent.keyboard("the{Escape}");

  expect(await screen.findByRole("group", { name: "Speed" })).toHaveTextContent("42wpm");
  await userEvent.click(screen.getByRole("button", { name: /New test/u }));
  expect(await screen.findByRole("timer")).toHaveTextContent("1:00");
});

it("the menu leads from the results to a new test and leaves a test alone", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.click(screen.getByRole("button", { name: "Test" }));
  expect(fetching.mock.calls.filter(([url]) => url === "/api/timed-tests")).toHaveLength(1);
  await userEvent.keyboard("t{Escape}");
  await screen.findByRole("group", { name: "Speed" });

  await userEvent.click(screen.getByRole("button", { name: "Test" }));

  expect(await screen.findByRole("timer")).toBeVisible();
});

it("gives the keyboard back to the test after a length is chosen", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "2 min" }));

  expect(document.body).toHaveFocus();
});

it("Enter at the end of a line: the switch changes the text, is kept and gives the keyboard back", async () => {
  render(<App />);
  const text = await screen.findByRole("group", { name: "Text to type" });

  await userEvent.click(screen.getByRole("switch", { name: "Enter at the end of a line" }));

  expect(text).toHaveTextContent("their house↵");
  const kept = fetching.mock.calls.filter(([, request]) => request?.method === "PUT");
  expect(kept).toEqual([["/api/page-settings", expect.objectContaining({ body: '{"enter_at_line_end":true}' })]]);
  await userEvent.keyboard("their house{Enter}");
  expect(screen.getByText("↵")).toHaveAttribute("data-look", "right");
  expect(screen.queryByRole("switch")).toBeNull();
  expect(startBodies()).toHaveLength(1);
});

it("keeps the keys of the length field out of the test", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "Custom" }));

  await userEvent.keyboard("90{Enter}");

  expect(startBodies()).toEqual(['{"seconds":60}', '{"seconds":90}']);
  expect(await screen.findByRole("timer")).toHaveClass("text-text-muted");
  await userEvent.keyboard("t");
  expect(screen.getByRole("timer")).toHaveClass("text-accent");
});

it("leaves the length field with Tab and keeps the test", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "Custom" }));

  await userEvent.keyboard("{Tab}");

  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  expect(fetching.mock.calls.filter(([url]) => url === "/api/timed-tests")).toHaveLength(1);
});

it("keeps a key pressed in the length field out of the test that began before its release", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "Custom" }));
  const user = userEvent.setup();
  await user.keyboard("90{Enter>}");
  await user.keyboard("t{/Enter}");
  act(() => {
    globalThis.dispatchEvent(new Event("pagehide"));
  });

  const sent = fetching.mock.calls.filter(([url]) => url.endsWith("/keys")).map(([, request]) => request?.body);
  expect(sent).toEqual([expect.stringContaining('"typed":"t"')]);
  expect(sent).toEqual([expect.not.stringContaining("Other")]);
});

it("trains what the user chose, and keeps the choice for the next time", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Practice");
  expect(screen.queryByRole("timer")).toBeNull();
  expect(screen.getByRole("button", { name: "Practice" })).toHaveAttribute("aria-current", "page");
  await userEvent.click(await screen.findByRole("radio", { name: "Home row" }));

  await openPlace("Start");

  expect(await screen.findByText("Practice: home row")).toBeVisible();
  expect(startBodies().at(-1)).toBe(
    '{"seconds":60,"practice":{"what":"letters","group":"home-row","chosen":[],"capitals":false}}',
  );
  await userEvent.keyboard("t{Escape}");
  await screen.findByRole("group", { name: "Speed" });
  await openPlace("Practice");
  expect(await screen.findByRole("radio", { name: "Home row" })).toBeChecked();
});

it("the menu leads from practice to a normal test", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Practice");
  await waitFor(() => {
    expect(screen.getByRole("button", { name: "Start" })).toBeEnabled();
  });
  await openPlace("Start");
  await screen.findByText(/^Practice: /u);

  await openPlace("Test");

  expect(await screen.findByRole("timer")).toBeVisible();
  expect(screen.queryByText(/^Practice: /u)).toBeNull();
  expect(screen.getByRole("button", { name: "Test" })).toHaveAttribute("aria-current", "page");
  expect(startBodies().at(-1)).toBe('{"seconds":60}');
});

it("Tab moves through the choice of practice", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Practice");
  await screen.findByRole("button", { name: "a" });

  await userEvent.tab();
  expect(screen.getByRole("button", { name: "Statistics" })).toHaveFocus();
  await userEvent.tab();
  expect(screen.getByRole("radio", { name: "Full practice" })).toHaveFocus();
  await userEvent.tab();

  expect(screen.getByRole("radio", { name: "Letters" })).toHaveFocus();
  expect(startBodies()).toHaveLength(1);
});

it("shows why there are no groups to choose from", async () => {
  render(<App />);
  await screen.findByRole("timer");
  fetching.mockResolvedValueOnce(Response.json({ message: "the page is not for you" }, { status: 403 }));

  await openPlace("Practice");

  expect(await screen.findByRole("alert")).toHaveTextContent("the page is not for you");
});

it("asks again for the groups while the trainer does not answer", async () => {
  render(<App />);
  await screen.findByRole("timer");
  fetching.mockRejectedValueOnce(new TypeError("failed"));

  await openPlace("Practice");

  expect(await screen.findByRole("alert")).toHaveTextContent("does not answer");
  expect(await screen.findByRole("radio", { name: "Home row" }, { timeout: 4000 })).toBeVisible();
  expect(screen.queryByRole("alert")).toBeNull();
});

it("All listed spots: one click starts practice of them and the keyboard belongs to it", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("t{Escape}");
  await userEvent.click(await screen.findByRole("button", { name: "Practise weak spots" }));

  expect(await screen.findByText("Practice: th ou")).toBeVisible();
  expect(screen.getByRole("timer")).toHaveTextContent("5:00");
  expect(stepBodies()).toEqual([
    '{"seconds":300,"spots":[{"what":"combinations","name":"th"},{"what":"combinations","name":"ou"}]}',
  ]);
  expect(document.body).toHaveFocus();
  await userEvent.keyboard("t");
  expect(screen.getByRole("timer")).toHaveClass("text-accent");
});

it("One spot of the report: practice of it waits, and is practice in the menu", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("t{Escape}");
  await userEvent.click(await screen.findByRole("button", { name: "Practise th" }));

  expect(await screen.findByText("Practice: th")).toBeVisible();
  expect(screen.getByRole("timer")).toHaveTextContent("5:00");
  expect(screen.getByRole("button", { name: "Practice" })).toHaveAttribute("aria-current", "page");
  expect(stepBodies()).toEqual(['{"seconds":300,"spots":[{"what":"combinations","name":"th"}]}']);
});

it("The next text follows new mistakes: they are picked and shown anew each time", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await openPlace("Practice");
  await userEvent.click(await screen.findByRole("radio", { name: "My mistakes" }));
  await userEvent.click(screen.getByRole("radio", { name: "Letters" }));
  await waitFor(() => {
    expect(screen.getByRole("button", { name: "Start" })).toBeEnabled();
  });
  await openPlace("Start");
  expect(await screen.findByText("Practice: r")).toBeVisible();
  await userEvent.keyboard("r{Escape}");

  await userEvent.click(await screen.findByRole("button", { name: /Practise again/u }));

  expect(await screen.findByRole("timer")).toHaveTextContent("5:00");
  expect(stepBodies()).toEqual(['{"seconds":300,"of":"letters"}', '{"seconds":300,"of":"letters"}']);
  await openPlace("Practice");
  expect(screen.getByRole("radio", { name: "My mistakes" })).toBeChecked();
  expect(screen.getByRole("radio", { name: "Letters" })).toBeChecked();
  const asked = fetching.mock.calls.filter(
    ([url, { method } = {}]) => url === "/api/mistake-practice" && method === "GET",
  );
  expect(asked).toHaveLength(2);
});

it("says that the trainer does not answer and how to start it", async () => {
  fetching.mockRejectedValue(new TypeError("failed"));
  render(<App />);

  expect(await screen.findByRole("alert")).toHaveTextContent(/does not answer.*typetrainer serve/u);
  fetching.mockImplementation((url: string) => Promise.resolve(trainer(url)));
});

it("shows why the trainer refused", async () => {
  fetching.mockResolvedValueOnce(Response.json({ message: "there are no random numbers" }, { status: 500 }));
  render(<App />);

  expect(await screen.findByRole("alert")).toHaveTextContent("there are no random numbers");
});

it.each([
  { event: "pagehide", state: "visible", sent: true },
  { event: "visibilitychange", state: "hidden", sent: true },
  { event: "visibilitychange", state: "visible", sent: false },
] as const)("on $event of a $state page sends the keys at once: $sent", async ({ event, state, sent }) => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.keyboard("t");
  const visibility = vi.spyOn(document, "visibilityState", "get").mockReturnValue(state);
  act(() => {
    document.dispatchEvent(new Event(event, { bubbles: true }));
  });
  visibility.mockRestore();

  const closing = fetching.mock.calls.filter(([url]) => url.endsWith("/keys"));
  expect(closing).toHaveLength(sent ? 1 : 0);
});
