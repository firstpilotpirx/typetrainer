import { render, screen } from "@testing-library/react";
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

it("before the start offers both lengths", async () => {
  const { onSecondsChange } = show();

  expect(screen.getByRole("timer")).toHaveTextContent("60");
  expect(screen.getByText(/Start typing/u)).toBeVisible();
  expect(screen.getByRole("radio", { name: "60 s" })).toBeChecked();
  await userEvent.click(screen.getByRole("radio", { name: "120 s" }));
  expect(onSecondsChange).toHaveBeenCalledExactlyOnceWith(120);
});

it("while the clock runs shows only the time and the text", () => {
  show({ started: true, secondsLeft: 38 });

  expect(screen.getByRole("timer")).toHaveTextContent("38");
  expect(screen.queryByText(/Start typing/u)).toBeNull();
  expect(screen.getByRole("radiogroup", { name: "Length of the test" }).parentElement).toHaveClass("invisible");
});
