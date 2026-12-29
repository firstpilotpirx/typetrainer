import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { LetterLookEnum } from "../model";
import { TypingScreen, type TypingScreenProps } from "./typing-screen";

const looks: readonly LetterLookEnum[] = ["right", "wrong", "corrected", "current"];

function show(change: Partial<TypingScreenProps> = {}) {
  const props: TypingScreenProps = {
    text: "their house",
    cursor: 3,
    lookOf: (place) => looks.at(place) ?? "coming",
    secondsLeft: 60,
    started: false,
    seconds: 60,
    onSecondsChange: vi.fn(),
    ...change,
  };
  render(<TypingScreen {...props} />);
  return props;
}

it("shows every letter with its look", () => {
  show();

  const letters = [...screen.getByRole("group", { name: "Text to type" }).querySelectorAll("[data-look]")];
  expect(letters.map((letter) => letter.textContent).join("")).toBe("their house ");
  expect(letters.slice(0, 5).map((letter) => letter.getAttribute("data-look"))).toEqual([...looks, "coming"]);
});

it("before the start offers the lengths", async () => {
  const { onSecondsChange } = show();

  expect(screen.getByRole("timer")).toHaveTextContent("1:00");
  expect(screen.getByText(/Start typing/u)).toBeVisible();
  expect(screen.getByRole("radio", { name: "1 min" })).toBeChecked();
  await userEvent.click(screen.getByRole("radio", { name: "2 min" }));
  expect(onSecondsChange).toHaveBeenCalledExactlyOnceWith(120);
});

it("while the clock runs shows only the time and the text", () => {
  show({ started: true, secondsLeft: 38 });

  expect(screen.getByRole("timer")).toHaveTextContent("38");
  expect(screen.queryByText(/Start typing/u)).toBeNull();
  expect(screen.getByRole("radiogroup", { name: "Length of the test" }).closest(".invisible")).not.toBeNull();
});

it("shows the time left in minutes and seconds from one minute up", () => {
  show({ started: true, seconds: 90, secondsLeft: 70 });

  expect(screen.getByRole("timer", { name: "Time left" })).toHaveTextContent("1:10");
});

it("says what is trained until the clock runs", () => {
  show({ title: "Practice: home row" });

  expect(screen.getByText("Practice: home row")).toBeVisible();
  cleanup();
  show({ title: "Practice: home row", started: true });
  expect(screen.getByText("Practice: home row").closest(".invisible")).not.toBeNull();
});
