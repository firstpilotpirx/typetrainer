import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type {
  MistakeListResponse,
  MistakePracticeResponse,
  MistakeResponse,
  PracticeResponse,
} from "../../../shared/api";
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

type Named = readonly [name: string, right: number];
const listed = (what: MistakeResponse["what"], ...found: readonly Named[]): MistakeResponse[] =>
  found.map(([name, right]) => ({ what, name, right }));
const found = (...mistakes: readonly MistakeResponse[]): MistakeListResponse => ({
  state: "found",
  mistakes: [...mistakes],
});
const letters = listed("letters", ["b", 87_000], ["r", 89_000]);
const mistakes: MistakePracticeResponse = {
  all: found(
    ...letters,
    ...listed("combinations", ["ob", 77_600], ["ght", 84_000]),
    ...listed("words", ["probably", 71_000], ["through", 80_000]),
  ),
  letters: found(...letters, ...listed("letters", ["u", 91_000])),
  combinations: found(...listed("combinations", ["ob", 77_600])),
  words: { state: "none", mistakes: [] },
  numbers: found(...listed("numbers", ["7", 88_000])),
  symbols: { state: "too_few", mistakes: [] },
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
        mistakes={mistakes}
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
  render(
    <PracticeScreen
      choice={FIRST_CHOICE}
      groups={undefined}
      mistakes={undefined}
      onChange={vi.fn()}
      onStart={vi.fn()}
    />,
  );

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

/** Every shown list with its cards. */
const cards = () =>
  screen.getAllByRole("list").map((list) => [
    list.getAttribute("aria-label"),
    within(list)
      .getAllByRole("listitem")
      .map(({ textContent }) => textContent),
  ]);

it("Two modes", async () => {
  show();
  expect(screen.getByRole("radio", { name: "Full practice" })).toBeChecked();
  await choose("Letters");
  await choose("Home row");
  await userEvent.click(screen.getByRole("button", { name: "a" }));

  await choose("My mistakes");
  expect(screen.queryByRole("radiogroup", { name: "Group" })).toBeNull();
  expect(screen.queryByRole("group", { name: "Single ones" })).toBeNull();
  expect(screen.queryByRole("switch", { name: "Capitals" })).toBeNull();
  await choose("Full practice");

  expect(screen.getByRole("radio", { name: "Home row" })).toBeChecked();
  expect(screen.getByRole("button", { name: "a" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.queryByRole("radiogroup", { name: "Which mistakes" })).toBeNull();
});

it("All kinds", async () => {
  const { onStart, seen } = show();
  await choose("My mistakes");

  expect(screen.getByRole("radio", { name: "All" })).toBeChecked();
  expect(cards()).toEqual([
    ["Letters", ["b87 %", "r89 %"]],
    ["Combinations", ["ob78 %", "ght84 %"]],
    ["Words", ["probably71 %", "through80 %"]],
  ]);
  expect(
    screen.getByText("Each mistake goes from keys to words. A line with few mistakes opens the next step."),
  ).toBeVisible();
  await userEvent.click(start());
  expect(onStart).toHaveBeenCalledOnce();
  expect(seen).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "mistakes", of: "all" }));
});

it("One kind", async () => {
  const { seen } = show();
  await choose("My mistakes");
  await choose("Letters");

  expect(cards()).toEqual([["Letters", ["b87 %", "r89 %", "u91 %"]]]);
  expect(seen).toHaveBeenLastCalledWith(expect.objectContaining({ of: "letters" }));
});

it.each([
  {
    scenario: "No samples yet",
    kind: "Symbols",
    says: "Too few samples yet. Start with full practice or a test, then your mistakes appear.",
  },
  { scenario: "No mistakes now", kind: "Words", says: "No weak spots now." },
])("$scenario", async ({ kind, says }) => {
  const { onStart } = show();
  await choose("My mistakes");
  await choose(kind);

  expect(screen.getByText(says)).toBeVisible();
  expect(screen.queryByRole("list")).toBeNull();
  expect(start()).toBeDisabled();
  await userEvent.click(start());
  expect(onStart).not.toHaveBeenCalled();
});
