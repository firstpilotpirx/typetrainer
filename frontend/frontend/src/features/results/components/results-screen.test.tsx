import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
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

function show(onNewTest = vi.fn()) {
  const keyboard = { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() } as const;
  render(<ResultsScreen test="t1" results={results} keyboard={keyboard} onNewTest={onNewTest} onPractise={vi.fn()} />);
}

beforeEach(() => {
  vi.stubGlobal(
    "fetch",
    vi.fn(() => new Promise(() => undefined)),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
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
