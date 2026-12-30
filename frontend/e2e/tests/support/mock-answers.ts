import type { Page } from "@playwright/test";
import { answerWithKeyboard } from "./keyboard-answer";
import { LETTER_ROWS } from "./statistics-answers";

const TEXT =
  "their house would never change after three other people learned the story because every small letter still " +
  "matters when the water runs under the bridge";
const SPEEDS = [48, 47, 45, 46, 41, 38, 42, 44, 43, 36, 40, 43];

const group = (id: string, items = "") => ({ id, items: Array.from(items), available: true });
const PRACTICE = {
  letters: [
    group("all", "qwertyuiopasdfghjklzxcvbnm"),
    group("top-row", "qwertyuiop"),
    group("home-row", "asdfghjkl"),
    group("bottom-row", "zxcvbnm"),
    group("left-hand", "qwertasdfgzxcvb"),
    group("right-hand", "yuiophjklnm"),
  ],
  combinations: ["2", "3", "4", "5"].map((id) => group(id)),
  words: [],
  numbers: [],
  symbols: [group("all", ".()"), group("punctuation", "."), group("brackets", "()[]{}<>"), group("signs", "@")],
};

type Spot = readonly [name: string, percent: number, delay?: number];

const spots = (what: string, id: string, ...found: readonly Spot[]) => ({
  state: "found",
  spots: found.map(([name, percent, delay]) => ({
    name,
    what,
    group: id,
    right: percent * 1000,
    ...(delay !== undefined && { delay_ms: delay }),
  })),
});
const mixedUp = (expected: string, typed: string, times: number) => ({ expected, typed, times });
/** The letters of the cards keep their numbers. */
const CARD_LETTERS = [
  { name: "r", right: 86, speed: 35 },
  { name: "b", right: 88, speed: 31 },
];
const WEAK_SPOTS = {
  letters: spots("letters", "all", ["r", 86, 340], ["b", 88, 390], ["u", 91, 310]),
  combinations: spots("combinations", "2", ["th", 84, 420], ["ou", 87, 380], ["ing", 89, 460]),
  words: spots("words", "all", ["through", 71, 510], ["another", 78, 450], ["would", 80, 430]),
  symbols: spots("symbols", "all", ["{", 74, 620], ["7", 82, 540], ["@", 85, 580]),
  mixed_up: [mixedUp("e", "i", 6), mixedUp("r", "s", 4), mixedUp("b", "v", 3), mixedUp("{", "[", 2)],
  keyboard_letters: LETTER_ROWS.map((row) => CARD_LETTERS.find(({ name }) => name === row.name) ?? row),
};

/** The combination of the picture; alone it looks like a misspelt word to the spelling check. */
const PART_OF_SECTION = "section".slice(1, 4);
const MISTAKES = {
  letters: [],
  combinations: [{ id: "3", mistakes: spots("combinations", "3", [PART_OF_SECTION, 84], ["ion", 88], ["ing", 89]) }],
  words: [],
  numbers: [],
  symbols: [],
};

const NONE = { state: "none", spots: [] };
const NO_WEAK_SPOTS = {
  letters: NONE,
  combinations: NONE,
  words: NONE,
  symbols: NONE,
  mixed_up: [],
  keyboard_letters: [],
};

const ENTER_LINES = [
  "their house would never change after three",
  "small people begin another long story about",
  "water and light under the open mountain sky",
];

/** Makes the trainer answer with the three lines of the pictures with Enter; returns the lines. */
export async function answerWithEnter(page: Page): Promise<readonly string[]> {
  await page.route("**/api/page-settings", (route) =>
    route.fulfill({ json: { enter_at_line_end: true, keyboard: "standard", layout: "qwerty" } }),
  );
  await page.route("**/api/timed-tests", (route) =>
    route.fulfill({ json: { id: "0".repeat(32), seconds: 60, words: ENTER_LINES.join(" ").split(" ") } }),
  );
  await page.route("**/api/tests/*/keys", (route) => route.fulfill({ status: 204 }));
  return ENTER_LINES;
}

/** Makes the trainer answer with the text and the invented numbers of the design pictures; most show no weak spots. */
export async function answerAsInTheDesign(page: Page, hasWeakSpots = false): Promise<void> {
  const weakSpots = hasWeakSpots ? WEAK_SPOTS : NO_WEAK_SPOTS;
  await answerWithKeyboard(page);
  await page.route("**/api/timed-tests", (route) =>
    route.fulfill({ json: { id: "0".repeat(32), seconds: 60, words: TEXT.split(" ") } }),
  );
  await page.route("**/api/practice", (route) => route.fulfill({ json: PRACTICE }));
  await page.route("**/api/practice/mistakes", (route) => route.fulfill({ json: MISTAKES }));
  await page.route("**/api/weak-spots", (route) => route.fulfill({ json: weakSpots }));
  await page.route("**/api/tests/*/keys", (route) => route.fulfill({ status: 204 }));
  await page.route("**/api/tests/*/finish", (route) =>
    route.fulfill({
      json: {
        speed: 42,
        accuracy: 94,
        consistency: 71,
        speed_by_time: SPEEDS.map((speed, at) => ({ second: (at + 1) * 5, speed })),
      },
    }),
  );
}
