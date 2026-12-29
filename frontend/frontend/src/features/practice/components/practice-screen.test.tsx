import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type { PracticeResponse } from "../../../shared/api";
import { FIRST_CHOICE, type PracticeChoice } from "../model";
import { PracticeScreen } from "./practice-screen";

const group = (id: string, items: string[] = [], available = true) => ({ id, items, available });
const groups: PracticeResponse = {
  letters: [group("all", ["a", "b", "r"]), group("home-row", ["a"])],
  combinations: [group("2", ["th", "he"]), group("3", ["the"])],
  words: [group("all"), group("short"), group("long", [], false)],
  numbers: [group("all", ["1", "0"])],
  symbols: [group("all", ["(", ")"]), group("brackets", ["(", ")"])],
};

function show(given: PracticeResponse | undefined = groups) {
  const onStart = vi.fn();
  const seen = vi.fn<(choice: PracticeChoice) => void>();
  function Choosing() {
    const [choice, setChoice] = useState(FIRST_CHOICE);
    return (
      <PracticeScreen
        choice={choice}
        groups={given}
        onChange={(next) => {
          seen(next);
          setChoice(next);
        }}
        onStart={onStart}
      />
    );
  }
  render(<Choosing />);
  return { onStart, seen };
}

const choose = (name: string) => userEvent.click(screen.getByRole("radio", { name }));
const start = () => screen.getByRole("button", { name: "Start" });

it("offers the five kinds and the groups of the chosen one", async () => {
  show();
  const names = (label: string) =>
    [...screen.getByRole("radiogroup", { name: label }).querySelectorAll("label")].map(
      ({ textContent }) => textContent,
    );

  expect(names("What to train")).toEqual(["Letters", "Combinations", "Words", "Numbers", "Symbols"]);
  expect(names("Group")).toEqual(["All", "Home row"]);
  await choose("Combinations");
  expect(names("Group")).toEqual(["2 letters", "3 letters"]);
  expect(screen.getByRole("radio", { name: "2 letters" })).toBeChecked();
  expect(screen.getByRole("button", { name: "th" })).toBeVisible();
});

it("a click chooses single items and a second one takes them out", async () => {
  const { seen } = show();
  expect(screen.getByText("Random from this group; click to choose only some")).toBeVisible();

  await userEvent.click(screen.getByRole("button", { name: "r" }));

  expect(screen.getByRole("button", { name: "r" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByRole("button", { name: "a" })).toHaveAttribute("aria-pressed", "false");
  expect(screen.getByText("Only the chosen ones")).toBeVisible();
  await userEvent.click(screen.getByRole("button", { name: "r" }));
  expect(seen).toHaveBeenLastCalledWith(expect.objectContaining({ chosen: [] }));
});

it("Group without words", async () => {
  const { onStart } = show();
  await choose("Words");
  expect(screen.getByText("Random from this group")).toBeVisible();
  await choose("Long");

  expect(screen.getByRole("status")).toHaveTextContent("The word list has no such word");
  expect(start()).toBeDisabled();
  await userEvent.click(start());
  expect(onStart).not.toHaveBeenCalled();
});

it("starts the choice", async () => {
  const { onStart } = show();
  await userEvent.click(start());

  expect(onStart).toHaveBeenCalledOnce();
});

it("waits for the groups before it can start", () => {
  render(<PracticeScreen choice={FIRST_CHOICE} groups={undefined} onChange={vi.fn()} onStart={vi.fn()} />);

  expect(start()).toBeDisabled();
});

it("switches capital letters", async () => {
  show();
  expect(screen.getByRole("switch", { name: "Capitals" })).not.toBeChecked();

  await userEvent.click(screen.getByRole("switch", { name: "Capitals" }));

  expect(screen.getByRole("switch", { name: "Capitals" })).toBeChecked();
});

it.each(["Numbers", "Symbols"])("No capitals for numbers and symbols: %s", async (kind) => {
  show();
  await userEvent.click(screen.getByRole("switch", { name: "Capitals" }));

  await choose(kind);

  expect(screen.queryByRole("switch")).toBeNull();
  await choose("Letters");
  expect(screen.getByRole("switch", { name: "Capitals" })).toBeChecked();
});
