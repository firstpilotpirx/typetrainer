// The agreed pictures of the courses, a lesson and Repeat; see screens.spec.ts for what they need.
import type { Page } from "@playwright/test";
import { CoursesPage, expect, StepsPage, test, TypingPage } from "../support";
import { expectDesignPart, expectDesignRows, expectDesignRowsPart } from "../support/expect-design";
import { expectStepsTyped, PICTURE_DENSITY } from "../support/expect-part";
import { answerWithKeyboard } from "../support/keyboard-answer";
import { answerWithLessons } from "../support/lessons-answers";
import { answerAsInTheDesign } from "../support/mock-answers";
import { realScreen } from "../support/real-screen";
import { answerWithRepeat } from "../support/steps-answers";

/** High enough for the highest picture. */
const PAGE = { width: 1280, height: 1100 };
const START = new Date("2026-01-31T09:30:00Z");
/** The place of the wrong letter and that of the cursor in the first line. */
const WRONG = 7;
const CURSOR = 16;
/** The heights of the pictures, in their own pixels. */
const LETTERS_HEIGHT = 2280;
/** The picture of several picked lessons has no choice of the layout: it is this high and stands between these parts. */
const LAYOUT_HEIGHT = 168;
const CARDS = { top: 0, height: 510 };
const PICKED = { top: 510, height: 1602 };
const COMBINATIONS_HEIGHT = 2964;

/** Where the parts of the typing screen stand in the picture, in CSS pixels; steps.spec.ts tells why they are parts. */
const PICTURED = {
  time: { x: 234.484375, y: 107.5, width: 89, height: 40 },
  steps: { x: 695.375, y: 107.5, width: 350.140625, height: 40 },
  text: { x: 234.484375, y: 186.5, width: 811.03125, height: 180 },
  hint: { x: 224.59375, y: 390.5, width: 830.8125, height: 19.5 },
};
/**
 * The parts of the results, in CSS pixels: the page has one more button, the way to the review, before the pictured ones.
 */
const RESULTS = [
  { name: "the menu", x: 0, y: 0, width: PAGE.width, height: 60 },
  { name: "the numbers", x: 0, y: 60, width: 520, height: 110 },
  { name: "the ways on", x: 746, y: 60, width: PAGE.width - 746, height: 110 },
  { name: "the lesson", x: 0, y: 170, width: PAGE.width, height: 373 },
];

test.use(realScreen(PAGE, PICTURE_DENSITY));

async function openCourses(page: Page, layout = "qwerty"): Promise<CoursesPage> {
  await answerAsInTheDesign(page);
  await answerWithKeyboard(page, { keyboard: "standard", layout });
  await answerWithLessons(page);
  const courses = new CoursesPage(page);
  await courses.open();
  return courses;
}

/** Types the first line of the lesson with one wrong letter and goes back into it, so that its share is known. */
async function typeAsInTheDesign(page: Page): Promise<void> {
  await page.clock.install({ time: START });
  const courses = await openCourses(page);
  await page.clock.pauseAt(new Date(START.getTime() + 60_000));
  await courses.start("a");
  const steps = new StepsPage(page);
  const typing = new TypingPage(page);
  const line = await steps.line();
  await typing.type(`${line.slice(0, WRONG)}x${line.slice(WRONG + 1)}`);
  await expect(steps.lastLine).toBeVisible();
  for (let place = line.length; place > WRONG; place -= 1) await page.keyboard.press("Backspace");
  await typing.type(line.slice(WRONG, CURSOR));
  await page.clock.fastForward(70_000);
  await expect(typing.timePassed).toHaveText("1:10");
}

for (const [theme, repeatHeight] of [
  ["light", 986],
  ["dark", 1000],
] as const) {
  test.describe(`Lessons, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("the letters look as agreed", async ({ page }, info) => {
      await openCourses(page, "colemak");
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: LETTERS_HEIGHT };
      await expectDesignRows(page, info, `courses-screen/letters-${theme}.design.png`, rows);
    });

    test("the combinations look as agreed", async ({ page }, info) => {
      const courses = await openCourses(page);
      await courses.course("N-grams").click();
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: COMBINATIONS_HEIGHT };
      await expectDesignRows(page, info, `courses-screen/combinations-${theme}.design.png`, rows);
    });

    test("several picked lessons look as agreed", async ({ page }, info) => {
      const courses = await openCourses(page);
      await courses.severalSwitch.click();
      for (const name of ["a", "l", "r"]) await courses.lesson(name).click();
      await page.mouse.move(0, 0);
      const picture = `courses-screen/several-${theme}.design.png`;
      await expectDesignRowsPart(page, info, { picture, part: CARDS }, CARDS);
      const rows = { ...PICKED, top: PICKED.top + LAYOUT_HEIGHT };
      await expectDesignRowsPart(page, info, { picture, part: PICKED }, rows);
    });

    test("Repeat looks as agreed", async ({ page }, info) => {
      await answerAsInTheDesign(page);
      await answerWithRepeat(page);
      await new StepsPage(page).open();
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: repeatHeight };
      await expectDesignRows(page, info, `repeat-screen/repeat-${theme}.design.png`, rows);
    });
  });
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`A typed lesson, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("a lesson looks as agreed", async ({ page }, info) => {
      await typeAsInTheDesign(page);
      const picture = `typing-screen/lesson-${theme}.design.png`;
      await expectStepsTyped(new TypingPage(page).timePassed, info, picture, PICTURED);
    });

    test("the results of a lesson look as agreed", async ({ page }, info) => {
      await typeAsInTheDesign(page);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("button", { name: "Next lesson: l" })).toBeVisible();
      await page.mouse.move(0, 0);
      for (const { name, x, y, width, height } of RESULTS) {
        await test.step(name, async () => {
          const part = {
            x: x * PICTURE_DENSITY,
            y: y * PICTURE_DENSITY,
            width: width * PICTURE_DENSITY,
            height: height * PICTURE_DENSITY,
          };
          const picture = `results-screen/lesson-${theme}.design.png`;
          await expectDesignPart(page, info, { picture, part }, { x, y, width, height });
        });
      }
    });
  });
}
