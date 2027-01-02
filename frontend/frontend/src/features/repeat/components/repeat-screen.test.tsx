import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import type {
  MistakeListResponse,
  MistakePracticeResponse,
  MistakeResponse,
  MistakeWishRequest,
} from "../../../shared/api";
import { RepeatScreen } from "./repeat-screen";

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

function show(given: MistakePracticeResponse | undefined = mistakes) {
  const onStart = vi.fn<(of: MistakeWishRequest) => void>();
  function Choosing() {
    const [of, setOf] = useState<MistakeWishRequest>("all");
    return (
      <RepeatScreen
        of={of}
        mistakes={given}
        onChange={setOf}
        onStart={() => {
          onStart(of);
        }}
      />
    );
  }
  render(<Choosing />);
  return onStart;
}

const choose = (name: string) => userEvent.click(screen.getByRole("radio", { name }));
const start = () => screen.getByRole("button", { name: "Start" });

it("waits for the mistakes before it can start", () => {
  render(<RepeatScreen of="all" mistakes={undefined} onChange={vi.fn()} onStart={vi.fn()} />);

  expect(start()).toBeDisabled();
});

it("Two modes", () => {
  show();

  const kinds = [...screen.getByRole("radiogroup").querySelectorAll("label")].map(({ textContent }) => textContent);
  expect(kinds).toEqual(["All", "Letters", "Combinations", "Words", "Numbers", "Symbols"]);
  expect(screen.queryByRole("switch")).toBeNull();
  expect(screen.getAllByRole("button")).toEqual([start()]);
});

/** Every shown list with its cards. */
const cards = () =>
  screen.getAllByRole("list").map((list) => [
    list.getAttribute("aria-label"),
    within(list)
      .getAllByRole("listitem")
      .map(({ textContent }) => textContent),
  ]);

it("All kinds", async () => {
  const onStart = show();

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
  expect(onStart).toHaveBeenCalledExactlyOnceWith("all");
});

it("One kind", async () => {
  const onStart = show();
  await choose("Letters");

  expect(cards()).toEqual([["Letters", ["b87 %", "r89 %", "u91 %"]]]);
  await userEvent.click(start());
  expect(onStart).toHaveBeenCalledExactlyOnceWith("letters");
});

it.each([
  {
    scenario: "No samples yet",
    kind: "Symbols",
    says: "Too few samples yet. Start with a lesson or a test, then your mistakes appear.",
  },
  { scenario: "No mistakes now", kind: "Words", says: "No weak spots now." },
])("$scenario", async ({ kind, says }) => {
  const onStart = show();
  await choose(kind);

  expect(screen.getByText(says)).toBeVisible();
  expect(screen.queryByRole("list")).toBeNull();
  expect(start()).toBeDisabled();
  await userEvent.click(start());
  expect(onStart).not.toHaveBeenCalled();
});
