import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { App } from "./app";

const results = { speed: 41.6, accuracy: 90.9, consistency: 70.2, speed_by_time: [{ second: 5, speed: 40 }] };

function trainer(url: string): Response {
  if (url === "/api/timed-tests") return Response.json({ id: "0".repeat(32), seconds: 60, words: ["their", "house"] });
  if (url.endsWith("/finish")) return Response.json(results);
  if (url.endsWith("/keys")) return new Response(null, { status: 204 });
  return Response.json({ name: "typetrainer", version: "0.1.0" });
}

const fetching = vi.fn<(url: string, request?: RequestInit) => Promise<Response>>((url) =>
  Promise.resolve(trainer(url)),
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

it("keeps the keys of the length field out of the test", async () => {
  render(<App />);
  await userEvent.click(await screen.findByRole("radio", { name: "Custom" }));

  await userEvent.keyboard("90{Enter}");

  const bodies = fetching.mock.calls.filter(([url]) => url === "/api/timed-tests").map(([, request]) => request?.body);
  expect(bodies).toEqual(['{"seconds":60}', '{"seconds":90}']);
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
