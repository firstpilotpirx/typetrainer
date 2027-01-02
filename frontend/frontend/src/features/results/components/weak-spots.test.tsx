import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { LadderSpotRequest, SpotListResponse, WeakSpotReportResponse } from "../../../shared/api";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { ResultsScreen } from "./results-screen";

const results = { speed: 41.6, accuracy: 94.2, consistency: 71.4, speed_by_time: [] };
const none: SpotListResponse = { state: "none", spots: [] };
const tooFew: SpotListResponse = { state: "too_few", spots: [] };
const overAll: WeakSpotReportResponse = {
  letters: { state: "found", spots: [{ name: "r", what: "letters", group: "all", right: 86_200, delay_ms: 340 }] },
  combinations: {
    state: "found",
    spots: [
      { name: "th", what: "combinations", group: "2", right: 84_000, delay_ms: 420 },
      { name: "ing", what: "combinations", group: "3", right: 89_000 },
    ],
  },
  words: { state: "found", spots: [{ name: "through", what: "words", group: "medium", right: 65_000, delay_ms: 510 }] },
  symbols: {
    state: "found",
    spots: [
      { name: "7", what: "numbers", group: "all", right: 82_000 },
      { name: "{", what: "symbols", group: "all", right: 85_000 },
    ],
  },
  keyboard_letters: [
    { name: "b", right: 97 },
    { name: "r", right: 86.2, speed: 35 },
  ],
  mixed_up: [
    { expected: "e", typed: "i", times: 6 },
    { expected: " ", typed: "s", times: 1 },
  ],
};
const ofThisTest: WeakSpotReportResponse = {
  letters: { state: "found", spots: [{ name: "b", what: "letters", group: "all", right: 50_000 }] },
  combinations: none,
  words: none,
  symbols: none,
  mixed_up: [],
  keyboard_letters: [{ name: "z", right: 50 }],
};

const keyboard: KeyboardChoice = { keyboard: "standard", layout: "qwerty", onChoose: vi.fn() };
const fetching = vi.fn<(url: string) => Promise<Response>>();

beforeEach(() => {
  vi.stubGlobal("fetch", fetching);
  answerWith(overAll);
});

afterEach(() => {
  vi.unstubAllGlobals();
  fetching.mockReset();
});

function answerWith(report: WeakSpotReportResponse) {
  fetching.mockImplementation((url) =>
    Promise.resolve(Response.json(url === "/api/tests/t1/weak-spots" ? ofThisTest : report)),
  );
}

function show() {
  const onPractise = vi.fn<(spots: readonly LadderSpotRequest[]) => void>();
  const onLearn = vi.fn<(spot: LadderSpotRequest) => void>();
  render(
    <ResultsScreen
      test="t1"
      results={results}
      keyboard={keyboard}
      onNewTest={vi.fn()}
      onReview={vi.fn()}
      onPractise={onPractise}
      onLearn={onLearn}
    />,
  );
  return { onPractise, onLearn };
}

const card = (name: string) => screen.getByRole("group", { name });
const spotButton = (name: string) => screen.findByRole("button", { name: `Practise ${name}` });
const practiseAll = () => screen.queryByRole("button", { name: "Practise weak spots" });

it("Report after a test", async () => {
  show();
  expect(screen.getByRole("group", { name: "Speed" })).toHaveTextContent("42wpm");
  expect(screen.queryByText("The weak spots could not be loaded.")).toBeNull();

  expect(await spotButton("r")).toHaveTextContent("r86 % · 340 ms");
  expect(screen.getByRole("heading", { name: "Weak spots" })).toBeVisible();
  expect(screen.getByRole("radio", { name: "All tests" })).toBeChecked();
  const names = ["Letters", "Combinations", "Words", "Numbers and symbols"].map((kind) =>
    within(card(kind))
      .getAllByRole("button")
      .map((button) => button.getAttribute("aria-label")),
  );
  expect(names).toEqual([
    ["Practise r"],
    ["Practise th", "Practise ing"],
    ["Practise through"],
    ["Practise 7", "Practise {"],
  ]);
  expect(await spotButton("ing")).toHaveTextContent(/^ing89 %$/u);
  expect(fetching.mock.calls).toHaveLength(1);
});

it("Only this test", async () => {
  show();
  await spotButton("r");

  await userEvent.click(screen.getByRole("radio", { name: "This test" }));

  expect(await spotButton("b")).toHaveTextContent("50 %");
  expect(screen.queryByRole("button", { name: "Practise r" })).toBeNull();
  expect(card("Words")).toHaveTextContent("No mistakes.");
  expect(screen.queryByRole("heading", { name: "Mixed up" })).toBeNull();
  await userEvent.click(screen.getByRole("radio", { name: "All tests" }));
  expect(await spotButton("r")).toBeVisible();
});

it("drops a report that comes after the user switched", async () => {
  let answer: (response: Response) => void = vi.fn();
  fetching.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  show();
  await userEvent.click(screen.getByRole("radio", { name: "This test" }));
  await spotButton("b");

  answer(Response.json(overAll));
  await Promise.resolve();

  expect(await spotButton("b")).toBeVisible();
  expect(screen.queryByRole("button", { name: "Practise r" })).toBeNull();
});

it("Too few samples in the report", async () => {
  answerWith({
    letters: none,
    combinations: tooFew,
    words: tooFew,
    symbols: tooFew,
    mixed_up: [],
    keyboard_letters: [],
  });
  show();

  expect(await screen.findByText("No weak spots.")).toBeVisible();
  expect(card("Letters")).toHaveTextContent("No weak spots.");
  for (const kind of ["Combinations", "Words", "Numbers and symbols"]) {
    expect(card(kind)).toHaveTextContent("Too few samples yet. Type more tests.");
  }
  expect(practiseAll()).toBeNull();
});

it("Mixed up pair", async () => {
  show();

  await screen.findByRole("heading", { name: "Mixed up" });
  const pairs = within(screen.getByRole("list", { name: "Mixed up" })).getAllByRole("listitem");
  expect(pairs.map(({ textContent }) => textContent)).toEqual(["e → i6 times", "space → s1 time"]);
});

it("Enter is no weak spot: a mixed up pair names it", async () => {
  answerWith({ ...overAll, mixed_up: [{ expected: "↵", typed: " ", times: 3 }] });
  show();

  const pairs = await screen.findByRole("list", { name: "Mixed up" });
  expect(pairs).toHaveTextContent("Enter → space3 times");
});

it.each([
  { trainer: "is silent", answer: () => Promise.reject(new TypeError("failed")) },
  {
    trainer: "refuses",
    answer: () => Promise.resolve(Response.json({ message: "the journal cannot be read" }, { status: 500 })),
  },
])("Weak spots cannot be loaded: the trainer $trainer", async ({ answer }) => {
  fetching.mockImplementation(answer);
  show();

  expect(await screen.findByText("The weak spots could not be loaded.")).toBeVisible();
  expect(screen.getByRole("group", { name: "Speed" })).toHaveTextContent("42wpm");
  expect(practiseAll()).toBeNull();
});

it("All listed spots", async () => {
  const { onPractise, onLearn } = show();
  await userEvent.click(await screen.findByRole("button", { name: "Practise weak spots" }));

  const spots = ["th", "ing"].map((name) => ({ what: "combinations", name }));
  expect(onPractise.mock.calls).toEqual([[spots]]);
  expect(onLearn).not.toHaveBeenCalled();
});

it("One spot of the report", async () => {
  const { onPractise, onLearn } = show();
  await userEvent.click(await spotButton("ing"));

  expect(onLearn.mock.calls).toEqual([[{ what: "combinations", name: "ing" }]]);
  expect(onPractise).not.toHaveBeenCalled();
});

it("Keyboard of this test", async () => {
  show();
  expect(await screen.findByRole("button", { name: "r: 86 %, 35 wpm" })).toBeVisible();

  await userEvent.click(screen.getByRole("radio", { name: "This test" }));

  expect(await screen.findByRole("button", { name: "z: 50 %" })).toHaveTextContent("z50 %");
  expect(screen.queryByRole("button", { name: "r: 86 %, 35 wpm" })).toBeNull();
});

it("the keyboard still shows the speed after another choice of tests", async () => {
  show();
  await screen.findByRole("button", { name: "r: 86 %, 35 wpm" });
  await userEvent.click(screen.getByRole("radio", { name: "Speed" }));

  await userEvent.click(screen.getByRole("radio", { name: "This test" }));

  expect(await screen.findByRole("button", { name: "z: 50 %" })).toHaveTextContent("z–");
});

it("Practice from the keyboard", async () => {
  const { onPractise, onLearn } = show();
  await userEvent.click(await screen.findByRole("button", { name: "b: 97 %" }));

  expect(onLearn.mock.calls).toEqual([[{ what: "letters", name: "b" }]]);
  expect(onPractise).not.toHaveBeenCalled();
});
