import { test as base } from "@playwright/test";
import { Trainer } from "./trainer";

export { expect } from "@playwright/test";
export { CoursesPage } from "./courses-page";
export { KeyboardMap } from "./keyboard-map";
export { openPlace } from "./menu";
export { ReviewPage } from "./review-page";
export { StatisticsPage } from "./statistics-page";
export { StepsPage } from "./steps-page";
export type { JournalLine, Trainer } from "./trainer";
export { typedEarlier } from "./typed-earlier";
export { TypingKeyboard } from "./typing-keyboard";
export { ENTER, TypingPage } from "./typing-page";
export { WeakSpotReport } from "./weak-spot-report";

/** A test with a running trainer; `page.goto("/")` opens its page. */
export const test = base.extend<{ words: readonly string[]; trainer: Trainer }>({
  /** The word list of the trainer; the built-in one when empty: `test.use({ words: ["their"] })`. */
  words: [[], { option: true }],
  trainer: async ({ words }, use) => {
    const trainer = await Trainer.prepare(words);
    try {
      await trainer.start();
      await use(trainer);
    } finally {
      await trainer.remove();
    }
  },
  baseURL: async ({ trainer }, use) => {
    await use(trainer.url);
  },
});
