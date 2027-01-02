import type { Page } from "@playwright/test";

type Percents = readonly [name: string, percent: number];
type Reached = readonly [name: string, first: number, last: number, step?: string];

const mistakes = (what: string, ...found: readonly Percents[]) =>
  found.map(([name, percent]) => ({ what, name, right: percent * 1000 }));
const LETTERS = mistakes("letters", ["b", 87], ["r", 89]);
const COMBINATIONS = mistakes("combinations", ["ob", 78], ["ght", 84]);
const WORDS = mistakes("words", ["probably", 71], ["through", 80]);
const list = (picked: readonly unknown[]) => ({ state: "found", mistakes: picked });

const LINES = [
  "able best about number problem table job",
  "job rob object robot global obey hobby",
  "about the best time number each because",
].map((text) => ({ what: "letters", name: "b", step: "words", words: text.split(" ") }));

const trained = (what: string, ...reached: readonly Reached[]) =>
  reached.map(([name, first, last, step]) => ({
    what,
    name,
    first_right: first * 1000,
    last_right: last * 1000,
    step: step ?? "mixed",
    passed: step === undefined,
  }));
const SPEEDS = [34, 36, 33, 38, 41, 39, 42, 40, 44, 43, 46, 45];
const SPEED_EVERY_S = 25;
const RESULTS = {
  speed: 41,
  accuracy: 94,
  consistency: 76,
  speed_by_time: SPEEDS.map((speed, at) => ({ second: (at + 1) * SPEED_EVERY_S, speed })),
  trained: [
    ...trained("letters", ["b", 84, 97]),
    ...trained("combinations", ["ob", 76, 96]),
    ...trained("words", ["probably", 70, 98]),
    ...trained("letters", ["r", 88, 97]),
    ...trained("combinations", ["ght", 80, 92, "words"]),
    ...trained("words", ["through", 79, 91, "combinations"]),
  ],
};

/** Makes the trainer answer with the mistakes, the lines and the results of the pictures of practice by steps. */
export async function answerWithSteps(page: Page): Promise<void> {
  const all = [...LETTERS, ...COMBINATIONS, ...WORDS];
  const kinds = { letters: list(LETTERS), combinations: list(COMBINATIONS), words: list(WORDS) };
  const start = {
    id: "0".repeat(32),
    seconds: 300,
    spots: all.map(({ what, name }) => ({ what, name })),
    lines: LINES,
  };
  await page.route("**/api/mistake-practice", (route) =>
    route.fulfill({
      json:
        route.request().method() === "POST"
          ? start
          : { all: list(all), ...kinds, numbers: list([]), symbols: list([]) },
    }),
  );
  await page.route("**/api/tests/*/lines", (route) => route.fulfill({ json: { line: LINES[0], last_right: 97_000 } }));
  await page.route("**/api/tests/*/finish", (route) => route.fulfill({ json: RESULTS }));
}

/** The mistakes of the picture of Repeat; no other kind is shown there. */
const REPEATED = [
  ...mistakes("letters", ["d", 88], ["b", 90]),
  ...mistakes("combinations", ["ght", 81], ["ou", 86]),
  ...mistakes("words", ["through", 60], ["probably", 71]),
];

/** Makes the trainer answer with the mistakes of the picture of Repeat. */
export async function answerWithRepeat(page: Page): Promise<void> {
  const [letters, combinations, words, numbers, symbols] = [[], [], [], [], []].map(list);
  await page.route("**/api/mistake-practice", (route) =>
    route.fulfill({ json: { all: list(REPEATED), letters, combinations, words, numbers, symbols } }),
  );
}
