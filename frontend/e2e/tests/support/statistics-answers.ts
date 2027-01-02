import type { Page } from "@playwright/test";
import { answerWithKeyboard } from "./keyboard-answer";

const LETTERS =
  "b:86:31 r:88:35 p:89:36 y:90:33 q:90:24 u:91:39 z:91:25 x:92:28 v:93:37 c:93:40 m:94:42 w:94:41 g:95:43 k:95:45 f:96:46 j:96:38 l:96:48 h:97:50 d:97:51 i:97:52 n:98:53 o:98:54 s:98:52 a:98:55 t:99:57 e:99:59";
const COMBINATIONS =
  "br:81:27 ough:82:28 th:84:34 pr:86:30 ing:88:36 ou:88:35 tion:89:33 ight:90:35 cr:91:34 tent:92:38 ch:93:41 st:94:44 er:96:50 the:97:55 in:98:56 an:98:57";
const WORDS =
  "through:71:25 brought:75:26 another:78:31 would:80:33 problem:82:29 probably:84:27 country:86:32 people:88:38 change:91:42 water:93:46 house:95:48 long:97:54 their:97:55 after:98:56";

/** How far each point of the drawn line lies from an even rise. */
const WAVES = [-0.9, -0.2, -0.7, 0.1, -0.4, 0.5, -0.1, 0.3, 0.9, 0.2, 0.7, 0.4, 1, 0.6, 1.1];

function table(text: string) {
  const rows = text.split(" ").map((entry) => {
    const [name, right, speed] = entry.split(":");
    return { name, right: Number(right), speed: Number(speed) };
  });
  return { count: rows.length, rows };
}

/** The letters of the pictures with their numbers. */
export const LETTER_ROWS = table(LETTERS).rows;

type Figures = Readonly<Record<"speed" | "accuracy" | "consistency", number>>;

/** The line of the pictures: it ends a little over the value. */
function valueAt(at: number, value: number, spread: number): number {
  const wave = WAVES.at(at) ?? 0;
  const rise = (at / (WAVES.length - 1) - 0.6) * spread;
  return Math.min(100, Math.round(value + rise + wave * spread * 0.3));
}

/** The numbers of June, as much better than those of May as the pictures say, and a point for every two days. */
function progress(now: Figures) {
  return {
    now,
    before: { speed: now.speed - 4, accuracy: now.accuracy - 1, consistency: now.consistency - 3 },
    points: WAVES.map((_, at) => ({
      from: `2026-06-${String(at * 2 + 1).padStart(2, "0")}`,
      slot: "two_days",
      speed: valueAt(at, now.speed, 9),
      accuracy: valueAt(at, now.accuracy, 4),
      consistency: valueAt(at, now.consistency, 8),
    })),
  };
}

const DAYS = WAVES.map((_, at) => ({ from: `2026-06-${String(at * 2 + 1).padStart(2, "0")}`, slot: "two_days" }));

/** The numbers of a kind of weak spots, how many were weak every two days, and its rows. */
function weakKind(learned: number, fresh: number, line: readonly number[], text = "") {
  const rows = text.split(" ").map((entry) => {
    const [name, then, now, state] = entry.split(":");
    return { name, then: Number(then), now: Number(now), state };
  });
  const points = DAYS.map((day, at) => ({ ...day, weak: line.at(at) }));
  return { weak: line.at(-1), learned, new: fresh, judged: true, count: rows.length, points, rows };
}

const WEAK_LETTERS =
  "b:82:88:better q:90:88:worse z:87:90:better p:86:92:better x:93:93:same v:94:93:new r:88:99:learned y:90:98:learned u:91:99:learned c:93:98:learned";
const ONE_ROW = "th:84:98:learned";
const WEAK = {
  letters: weakKind(4, 1, [9, 9, 10, 9, 9, 8, 8, 9, 8, 7, 7, 7, 6, 6, 6], WEAK_LETTERS),
  combinations: weakKind(11, 3, [31, 31, 30, 31, 29, 28, 28, 27, 27, 26, 25, 25, 24, 23, 23], ONE_ROW),
  words: weakKind(7, 2, [18, 18, 17, 18, 17, 16, 16, 15, 15, 15, 14, 14, 14, 13, 13], ONE_ROW),
};

const TESTS = [
  ["06-30T18:10", 60, 49, 95, 6, 1],
  ["06-30T18:07", 60, 47, 93, 11, 2],
  ["06-30T09:12", 180, 48, 96, 19, 0],
  ["06-29T20:31", 60, 51, 97, 5, 0],
  ["06-29T20:29", 60, 46, 92, 13, 4],
  ["06-28T08:55", 300, 45, 94, 41, 3],
  ["06-28T08:49", 60, 48, 95, 8, 1],
  ["06-27T19:02", 30, 52, 98, 2, 0],
] as const;
const HISTORY = {
  count: 168,
  corrections: { mistakes: 1312, corrected: 1190, left: 122, erased: 2046, seconds: 840, share: 8 },
  rows: TESTS.map(([at, seconds, speed, accuracy, mistakes, left], row) => ({
    test: String(row).padStart(32, "0"),
    started_at: `2026-${at}:00+02:00`,
    seconds,
    speed,
    accuracy,
    mistakes,
    left,
  })),
};

/** After a word `[3]` names the place of a corrected letter, `{3}` of one left wrong. */
const TYPED =
  "people go through[3] the old house and bring water for another[2] long day while the problem[3] of the country[1] would change after every small step{2} they make together[1] near the river";
const MARKS = new Map([
  ["[", "corrected"],
  ["{", "wrong"],
]);
const mistake = (word: string, at: number, typed: string, erased: number) => ({
  word,
  at,
  needed: word.charAt(at),
  typed,
  erased,
  corrected: erased > 0,
});
const REVIEW = {
  started_at: "2026-06-30T18:10:00+02:00",
  seconds: 60,
  speed: 49,
  accuracy: 95,
  corrections: { mistakes: 6, corrected: 5, left: 1, erased: 8, seconds: 4, share: 7 },
  text: TYPED.split(/(?<= )/).flatMap((part) => {
    const [word = "", sign = "", at = ""] = part.split(/([[{])/);
    const mark = MARKS.get(sign);
    if (mark === undefined) return [{ letters: part, mark: "right" }];
    const place = Number.parseInt(at, 10);
    return [
      { letters: word.slice(0, place), mark: "right" },
      { letters: word.charAt(place), mark },
      { letters: `${word.slice(place + 1)} `, mark: "right" },
    ];
  }),
  mistakes: [
    mistake("through", 3, "p", 1),
    mistake("another", 2, "i", 3),
    mistake("problem", 3, "v", 1),
    mistake("country", 1, "u", 2),
    mistake("step", 2, "r", 0),
    mistake("together", 1, "i", 1),
  ],
};

/** Makes the trainer answer with the invented statistics of the design pictures. */
export async function answerWithStatistics(page: Page): Promise<void> {
  const statistics = {
    ...progress({ speed: 47, accuracy: 94, consistency: 72 }),
    tests: 168,
    letters: table(LETTERS),
    combinations: table(COMBINATIONS),
    words: table(WORDS),
  };
  const ofSpot = progress({ speed: 34, accuracy: 84, consistency: 72 });
  await answerWithKeyboard(page);
  await page.route("**/api/statistics?*", (route) => route.fulfill({ json: statistics }));
  await page.route("**/api/statistics/spot?*", (route) => route.fulfill({ json: ofSpot }));
  await page.route("**/api/statistics/weak?*", (route) => route.fulfill({ json: WEAK }));
  await page.route("**/api/statistics/tests?*", (route) => route.fulfill({ json: HISTORY }));
  await page.route("**/api/tests/*/review", (route) => route.fulfill({ json: REVIEW }));
}
