import type { Page } from "@playwright/test";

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
  combinations: [],
  words: [],
  numbers: [],
  symbols: [group("all", ".()"), group("punctuation", "."), group("brackets", "()[]{}<>"), group("signs", "@")],
};

/** Makes the trainer answer with the text and the invented numbers of the design pictures. */
export async function answerAsInTheDesign(page: Page): Promise<void> {
  await page.route("**/api/timed-tests", (route) =>
    route.fulfill({ json: { id: "0".repeat(32), seconds: 60, words: TEXT.split(" ") } }),
  );
  await page.route("**/api/practice", (route) => route.fulfill({ json: PRACTICE }));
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
