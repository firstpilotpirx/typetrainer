// The agreed pictures of practice by steps: the typing screen and the results; see screens.spec.ts for what they need.
import type { Locator, Page, TestInfo } from "@playwright/test";
import { expect, StepsPage, test, TypingPage } from "../support";
import { type Area, expectDesignPart, expectDesignRows } from "../support/expect-design";
import { answerAsInTheDesign } from "../support/mock-answers";
import { realScreen } from "../support/real-screen";
import { answerWithSteps } from "../support/steps-answers";

const PAGE = { width: 1280, height: 720 };
const DENSITY = 3;
const START = new Date("2026-01-31T09:30:00Z");
/** The place of the wrong letter and that of the cursor in the first line. */
const WRONG = 7;
const CURSOR = 16;

/**
 * Where the parts of the typing screen stand in the picture, in CSS pixels. The page holds the space after a line, so
 * its text is wider than the pictured one, and it keeps the row of the lengths, so the text does not move at the start:
 * each part is compared on its own. The hint stands in the middle, so its part is as wide as on the page.
 */
const PICTURED = {
  timeLeft: { x: 244.375, y: 107.5, width: 89, height: 40 },
  steps: { x: 656.5, y: 107.5, width: 379, height: 40 },
  text: { x: 244.375, y: 186.5, width: 791.25, height: 180 },
  hint: { x: 234.484375, y: 390.5, width: 811.03125, height: 19.5 },
};
const HINT_UNDER_TEXT = 24;

test.use(realScreen(PAGE, DENSITY));

/** Types the first line with one wrong letter and goes back into it, so that its share is known. */
async function typeAsInTheDesign(page: Page): Promise<void> {
  await answerAsInTheDesign(page);
  await answerWithSteps(page);
  await page.clock.install({ time: START });
  const steps = new StepsPage(page);
  const typing = new TypingPage(page);
  await steps.open();
  await page.clock.pauseAt(new Date(START.getTime() + 60_000));
  await steps.start("All");
  const line = await steps.line();
  await typing.type(`${line.slice(0, WRONG)}x${line.slice(WRONG + 1)}`);
  await expect(steps.lastLine).toBeVisible();
  for (let place = line.length; place > CURSOR; place -= 1) await page.keyboard.press("Backspace");
  await page.clock.fastForward(78_000);
  await expect(typing.timeLeft).toHaveText("3:42");
}

async function boxOf(part: Locator): Promise<Area> {
  const box = await part.boundingBox();
  if (box === null) throw new Error("a part of the screen is not on the page");
  return box;
}

/** A part of the page looks like the same part of the picture, whose place on the page is another one. */
async function expectPart(part: Locator, info: TestInfo, picture: string, pictured: Area): Promise<void> {
  const box = await boxOf(part);
  const x = Math.floor(pictured.x);
  const y = Math.floor(pictured.y);
  const size = { width: Math.ceil(pictured.width) + 1, height: Math.ceil(pictured.height) + 1 };
  const design = {
    x: x * DENSITY,
    y: y * DENSITY,
    width: size.width * DENSITY,
    height: size.height * DENSITY,
  };
  const clip = { x: box.x - (pictured.x - x), y: box.y - (pictured.y - y), ...size };
  await expectDesignPart(part.page(), info, { picture, part: design }, clip);
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`Practice by steps, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("the typing screen looks as agreed", async ({ page }, info) => {
      await typeAsInTheDesign(page);
      const steps = new StepsPage(page);
      const { text, timeLeft } = new TypingPage(page);
      const picture = `typing-screen/steps-${theme}.design.png`;
      await expectPart(timeLeft, info, picture, PICTURED.timeLeft);
      await expectPart(steps.header, info, picture, PICTURED.steps);
      await expectPart(text, info, picture, PICTURED.text);
      await expectPart(steps.lastLine, info, picture, PICTURED.hint);
    });

    test("the results look as agreed", async ({ page }, info) => {
      await typeAsInTheDesign(page);
      await page.keyboard.press("Escape");
      await expect(new StepsPage(page).trained).toHaveCount(6);
      await expectDesignRows(page, info, `results-screen/trained-${theme}.design.png`, { top: 0, height: 2087 });
    });
  });
}

test("the steps take the place of the lengths and the text does not move", async ({ page }) => {
  await answerAsInTheDesign(page);
  await answerWithSteps(page);
  const steps = new StepsPage(page);
  const { text, timeLeft, lengths } = new TypingPage(page);
  await steps.open();
  await steps.start("All");
  await expect(lengths).toBeVisible();
  const before = [await boxOf(text), await boxOf(timeLeft)];

  await steps.typeLine();

  await expect(steps.header).toBeVisible();
  await expect(lengths).toHaveCount(0);
  expect([await boxOf(text), await boxOf(timeLeft)]).toEqual(before);
  const { y, height } = await boxOf(text);
  expect((await boxOf(steps.lastLine)).y - (y + height)).toBeCloseTo(HINT_UNDER_TEXT, 1);
});
