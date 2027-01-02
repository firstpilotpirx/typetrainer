import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { LetterLookEnum } from "../model";
import { TypingScreen, type TypingScreenProps } from "./typing-screen";

const looks: readonly LetterLookEnum[] = ["right", "wrong", "corrected", "current"];

function show(change: Partial<TypingScreenProps> = {}) {
  const props: TypingScreenProps = {
    lines: [{ start: 0, letters: "their house " }],
    enterAtLineEnd: false,
    onEnterAtLineEndChange: vi.fn(),
    isKeyboardShown: false,
    onKeyboardShownChange: vi.fn(),
    choice: { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() },
    held: new Map(),
    cursor: 3,
    lookOf: (place) => looks.at(place) ?? "coming",
    wrongLetterAt: () => undefined,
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

it("Wrong letter below the expected one", () => {
  show({ wrongLetterAt: (place) => (place === 1 ? "r" : undefined) });

  const text = screen.getByRole("group", { name: "Text to type" });
  const typed = [...text.querySelectorAll("[data-look]")].map((letter) => letter.getAttribute("data-typed"));
  expect(typed.slice(0, 3)).toEqual([null, "r", null]);
  expect(typed.filter((letter) => letter !== null)).toHaveLength(1);
  expect(text.textContent).toBe("their house ");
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

it("Switching before typing", async () => {
  const { onEnterAtLineEndChange } = show();
  const name = "Enter at the end of a line";
  expect(screen.getByRole("switch", { name })).not.toBeChecked();

  await userEvent.click(screen.getByText(name));

  expect(onEnterAtLineEndChange).toHaveBeenCalledExactlyOnceWith(true);
  expect(document.body).toHaveFocus();
});

it("Hidden while typing", () => {
  const name = "Enter at the end of a line";
  show({ enterAtLineEnd: true });
  expect(screen.getByRole("switch", { name })).toBeChecked();
  cleanup();

  show({ enterAtLineEnd: true, started: true });

  expect(screen.queryByRole("switch", { name })).toBeNull();
});

it("shows Enter smaller than the letters and with its look", () => {
  show({ lines: [{ start: 0, letters: "a↵" }], lookOf: () => "wrong" });

  expect(screen.getByText("↵")).toHaveClass("text-sign", "text-danger");
  expect(screen.getByText("a")).not.toHaveClass("text-sign");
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

const inWords = { spots: [], name: "b", step: "words", lastRight: 97_300 } as const;
const stepList = () => screen.getByRole("list", { name: "Steps" });

it("Step on the screen", () => {
  show({ steps: inWords, started: true });

  expect(screen.getByText("b")).toBeVisible();
  const steps = within(stepList()).getAllByRole("listitem");
  expect(steps.map(({ textContent }) => textContent)).toEqual([
    "Keys, done",
    "N-grams, done",
    "3Words, current",
    "4Mixed, waiting",
  ]);
  expect(steps.map((step) => step.getAttribute("aria-current"))).toEqual([null, null, "step", null]);
  expect(screen.queryByRole("radiogroup", { name: "Length of the test" })).toBeNull();
});

it("the lengths stand in the place of the steps until the clock runs", () => {
  show({ steps: inWords });

  expect(screen.queryByRole("list")).toBeNull();
  expect(screen.getByRole("radiogroup", { name: "Length of the test" })).toBeVisible();
  expect(screen.getByText(/Start typing/u)).toHaveTextContent("Tab new text");
});

it("Last line", () => {
  show({ steps: inWords, started: true });
  expect(screen.getByText(/Last line/u)).toHaveTextContent(/^Last line 97 % · Esc finish$/u);
  cleanup();

  show({ steps: { ...inWords, lastRight: undefined }, started: true });

  expect(screen.queryByText(/Last line/u)).toBeNull();
  expect(screen.getByText(/finish/u)).toHaveTextContent(/^Esc finish$/u);
});

it("Time of a lesson", () => {
  show({ steps: inWords, started: true, secondsPassed: 70 });

  expect(screen.getByRole("timer", { name: "Time passed" })).toHaveTextContent("1:10");
  expect(screen.queryByRole("timer", { name: "Time left" })).toBeNull();
});

it("No length", () => {
  show({ title: "Lesson: home row mix", steps: inWords, secondsPassed: 0 });

  expect(screen.queryByRole("radiogroup")).toBeNull();
  expect(screen.getByText("Lesson: home row mix")).toBeVisible();
  expect(stepList()).toBeVisible();
  expect(screen.getByText(/Start typing/u)).toBeVisible();
  cleanup();

  show({ title: "Lesson: home row mix", steps: inWords, secondsPassed: 1, started: true });
  expect(screen.queryByText("Lesson: home row mix")).toBeNull();
});
