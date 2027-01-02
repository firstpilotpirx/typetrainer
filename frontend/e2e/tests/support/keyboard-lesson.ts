import type { Page } from "@playwright/test";
import { CoursesPage } from "./courses-page";
import { answerWithKeyboard } from "./keyboard-answer";
import { answerWithLessons } from "./lessons-answers";
import { answerAsInTheDesign } from "./mock-answers";

const LINES = [
  "Blue bird about number bring table",
  "double Bring above board member best",
  "bubble Begin table cable Number back",
].map((text) => ({ what: "letters", name: "b", step: "mixed", words: text.split(" ") }));
const START = {
  id: "0".repeat(32),
  seconds: 3600,
  spots: [{ what: "letters", name: "b" }],
  lines: LINES,
  lesson: { capitals: true },
};

/** Opens the lesson of the pictures with the keyboard below its text, in QWERTY. */
export async function openLessonWithKeyboard(page: Page, keyboard: string): Promise<void> {
  await answerAsInTheDesign(page);
  await answerWithLessons(page);
  await page.route("**/api/lessons", (route) => route.fulfill({ json: START }));
  await answerWithKeyboard(page, { keyboard, layout: "qwerty" }, true);
  const courses = new CoursesPage(page);
  await courses.open();
  await courses.start("b");
}

/** Opens a test of one letter with the keyboard below it, in QWERTY, and types it all: no key is the next one. */
export async function openKeyboardWithoutMarks(page: Page, keyboard: string): Promise<void> {
  await answerAsInTheDesign(page);
  await page.route("**/api/timed-tests", (route) =>
    route.fulfill({ json: { id: "0".repeat(32), seconds: 60, words: ["a"] } }),
  );
  await answerWithKeyboard(page, { keyboard, layout: "qwerty" }, true);
  await page.goto("/");
  await page.getByRole("region", { name: "Keyboard" }).waitFor();
  await page.keyboard.type("a ");
}
