// The agreed pictures of the typing screen in a test; see screens.spec.ts for what they need.
import type { Locator, Page } from "@playwright/test";
import { test, TypingPage } from "../support";
import { expectDesignPart } from "../support/expect-design";
import { boxOf, expectPart, PICTURE_DENSITY } from "../support/expect-part";
import { openAsInTheDesign } from "../support/open-as-in-the-design";
import { realScreen } from "../support/real-screen";

const PAGE = { width: 1280, height: 720 };
/** The menu stands at the same place in the picture, in CSS pixels. */
const MENU = { x: 0, y: 0, width: PAGE.width, height: 45 };
/**
 * Where the other parts stand in the picture, in CSS pixels: higher than on the page, which is centred by height, so
 * each part is compared on its own. The hint stands in the middle, so its part is as wide as on the page.
 */
const PICTURED = {
  timeLeft: { x: 204.8125, y: 107.5, width: 44, height: 40 },
  text: { x: 204.8125, y: 186.5, width: 870.375, height: 180 },
  hint: { x: 194.921875, y: 390.5, width: 890.15625, height: 18 },
};

test.use(realScreen(PAGE, PICTURE_DENSITY));

/**
 * The page holds the space after a line, so its centred text begins at another part of a pixel than the pictured one,
 * and the ends of the underlines are blurred another way. Moves the text by less than a pixel of the screen to that part.
 */
async function meetPixelsOfPicture(page: Page, text: Locator): Promise<void> {
  const { x } = await boxOf(text);
  const shift = (PICTURED.text.x - x) % (1 / PICTURE_DENSITY);
  await page.getByRole("main").evaluate((main, margin) => {
    main.style.setProperty("margin-left", `${String(margin)}px`);
  }, 2 * shift);
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`Typing screen, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("looks as agreed", async ({ page }, info) => {
      await openAsInTheDesign(page);
      const { timeLeft, text, hint } = new TypingPage(page);
      await meetPixelsOfPicture(page, text);
      const picture = `typing-screen/typing-${theme}.design.png`;
      const menu = {
        x: 0,
        y: 0,
        width: MENU.width * PICTURE_DENSITY,
        height: MENU.height * PICTURE_DENSITY,
      };
      await expectDesignPart(page, info, { picture, part: menu }, MENU);
      await expectPart(timeLeft, info, picture, PICTURED.timeLeft);
      await expectPart(text, info, picture, PICTURED.text);
      await expectPart(hint, info, picture, PICTURED.hint);
    });
  });
}
