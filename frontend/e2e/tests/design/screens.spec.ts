// The pictures are the agreed ones of the change without the parts that are not built yet.
// They are drawn with the system fonts of macOS, so these tests hold on macOS only.
import type { Page } from "@playwright/test";
import { expect, test, TypingPage } from "../support";
import { expectDesign } from "../support/expect-design";
import { answerAsInTheDesign } from "../support/mock-answers";

const START = new Date("2026-01-31T09:30:00Z");
const PAGE = { width: 1280, height: 720 };
/** The part of the page a picture shows: its top. */
const TYPING_AREA = { x: 0, y: 0, width: PAGE.width, height: 522 };
const RESULTS_AREA = { x: 0, y: 0, width: PAGE.width, height: 360 };
/** The lengths and the row of the field under them, with an edge around both. */
const FIELD_SIZE = { width: 406, height: 88 };
const FIELD_EDGE = 6;

test.use({ viewport: PAGE });

/** Types as the picture shows: 3 corrected letters, 1 wrong one, the cursor in "three". */
async function typeAsInTheDesign(typing: TypingPage): Promise<void> {
  await typing.typeWithBackspace("their ho", "x", "use");
  await typing.typeWithBackspace(" wo", "x", "uld");
  await typing.typeWithBackspace(" never c", "x", "hange");
  await typing.type(" aftwr thre");
}

/** Opens the page and types until 38 seconds are left. */
async function openAsInTheDesign(page: Page): Promise<void> {
  await answerAsInTheDesign(page);
  await page.clock.install({ time: START });
  const typing = new TypingPage(page);
  await typing.open();
  await page.clock.pauseAt(new Date(START.getTime() + 60_000));
  await typeAsInTheDesign(typing);
  await page.clock.fastForward(22_000);
  await expect(typing.timeLeft).toHaveText("38");
}

/** Takes a length of 90 seconds and opens its field again, as the picture shows. */
async function openFieldAsInTheDesign(page: Page): Promise<TypingPage> {
  await answerAsInTheDesign(page);
  const typing = new TypingPage(page);
  await typing.open();
  await typing.openLengthField();
  await page.keyboard.type("90");
  await page.keyboard.press("Enter");
  await typing.openLengthField("1:30");
  // Puts the caret behind the number, which is selected at first.
  await page.keyboard.press("End");
  return typing;
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`Typing screen, ${theme}`, () => {
    test.use({ colorScheme: theme, deviceScaleFactor: 3 });

    test("looks as agreed", async ({ page }, info) => {
      await openAsInTheDesign(page);
      await expectDesign(page, info, `typing-screen/typing-${theme}.design.png`, TYPING_AREA);
    });
  });

  test.describe(`Field of a length, ${theme}`, () => {
    test.use({ colorScheme: theme, deviceScaleFactor: 3 });

    test("looks as agreed", async ({ page }, info) => {
      const typing = await openFieldAsInTheDesign(page);
      const box = await typing.lengths.boundingBox();
      if (box === null) throw new Error("the lengths are not on the page");
      const x = box.x + box.width + FIELD_EDGE - FIELD_SIZE.width;
      const area = { x, y: box.y - FIELD_EDGE, ...FIELD_SIZE };
      await expectDesign(page, info, `typing-screen/length-field-${theme}.design.png`, area);
    });
  });

  test.describe(`Results, ${theme}`, () => {
    // The density of the agreed picture: resampling a denser one moves the thin lines of the chart.
    test.use({ colorScheme: theme, deviceScaleFactor: 2 });

    test("look as agreed", async ({ page }, info) => {
      await openAsInTheDesign(page);
      await page.keyboard.press("Escape");
      await expect(new TypingPage(page).figure("Speed")).toBeVisible();
      await expectDesign(page, info, `results-screen/results-${theme}.design.png`, RESULTS_AREA);
    });
  });
}
