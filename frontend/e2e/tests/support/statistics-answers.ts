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
}
