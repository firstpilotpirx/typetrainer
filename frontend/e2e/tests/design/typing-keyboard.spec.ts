// The agreed pictures of a lesson with the keyboard below its text; see screens.spec.ts for what they need.
import { expect, test, TypingKeyboard, TypingPage } from "../support";
import { expectPart, PICTURE_DENSITY } from "../support/expect-part";
import { openLessonWithKeyboard } from "../support/keyboard-lesson";
import { realScreen } from "../support/real-screen";

/** High enough for the highest picture. */
const PAGE = { width: 1280, height: 900 };
/**
 * Where the parts stand in the pictures, in CSS pixels. The page has a row for the title of the lesson, so they stand
 * lower there, and each part is compared on its own.
 */
const TEXT = { x: 274.046875, y: 142.5, width: 731.90625, height: 180 };
const BEFORE = {
  keyboardSwitch: { x: 227.671875, y: 392, width: 101.390625, height: 20 },
  layouts: { x: 353.0625, y: 386, width: 324.1875, height: 32 },
  enterSwitch: { x: 860.25, y: 392, width: 192.0625, height: 20 },
  frame: { x: 211, y: 442, width: 858, height: 367 },
};
const TYPING = {
  keyboardSwitch: { x: 589.296875, y: 382, width: 101.390625, height: 20 },
  frame: { x: 183, y: 422, width: 914, height: 334 },
};

test.use(realScreen(PAGE, PICTURE_DENSITY));

for (const theme of ["light", "dark"] as const) {
  test.describe(`Keyboard below the text, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("looks as agreed before typing", async ({ page }, info) => {
      await openLessonWithKeyboard(page, "dactyl_3x5");
      await page.mouse.move(0, 0);
      const keyboard = new TypingKeyboard(page);
      const { text, enterLabel } = new TypingPage(page);
      await expect(keyboard.next).toHaveText(["b", "⇧"]);
      const picture = `typing-screen/keyboard-before-${theme}.design.png`;
      await expectPart(text, info, picture, TEXT);
      await expectPart(keyboard.label, info, picture, BEFORE.keyboardSwitch);
      await expectPart(keyboard.layouts, info, picture, BEFORE.layouts);
      await expectPart(enterLabel, info, picture, BEFORE.enterSwitch);
      await expectPart(keyboard.frame, info, picture, BEFORE.frame);
    });

    test("looks as agreed while typing", async ({ page }, info) => {
      await openLessonWithKeyboard(page, "standard");
      await page.mouse.move(0, 0);
      const keyboard = new TypingKeyboard(page);
      const { text } = new TypingPage(page);
      await page.keyboard.type("Blue bi");
      // "r" and a wrong "x" stay held, and the place of the wrong letter is empty again.
      await page.keyboard.down("r");
      await page.keyboard.down("x");
      await page.keyboard.press("Backspace");
      await expect(keyboard.next).toHaveText("d");
      const picture = `typing-screen/keyboard-typing-${theme}.design.png`;
      await expectPart(text, info, picture, TEXT);
      await expectPart(keyboard.label, info, picture, TYPING.keyboardSwitch);
      await expectPart(keyboard.frame, info, picture, TYPING.frame);
    });
  });
}
