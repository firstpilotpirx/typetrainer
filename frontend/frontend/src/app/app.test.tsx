import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "./app";

const results = { speed: 41.6, accuracy: 90.9, consistency: 70.2, speed_by_time: [{ second: 5, speed: 40 }] };

function trainer(url: string): Response {
  if (url === "/api/tests") return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url.endsWith("/finish")) return Response.json(results);
  if (url.endsWith("/keys")) return new Response(null, { status: 204 });
  return Response.json({ name: "typetrainer", version: "0.1.0" });
}

const fetching = vi.fn((url: string) => Promise.resolve(trainer(url)));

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
  expect(await screen.findByRole("timer")).toHaveTextContent("60");
});

it("the menu leads from the results to a new test and leaves a test alone", async () => {
  render(<App />);
  await screen.findByRole("timer");
  await userEvent.click(screen.getByRole("button", { name: "Test" }));
  expect(fetching.mock.calls.filter(([url]) => url === "/api/tests")).toHaveLength(1);
  await userEvent.keyboard("t{Escape}");
  await screen.findByRole("group", { name: "Speed" });

  await userEvent.click(screen.getByRole("button", { name: "Test" }));

  expect(await screen.findByRole("timer")).toBeVisible();
});

it("gives the keyboard back to the test after a length is chosen", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "120 s" }));

  expect(document.body).toHaveFocus();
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
