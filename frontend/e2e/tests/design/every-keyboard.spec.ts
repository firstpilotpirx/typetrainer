// The agreed picture of every keyboard; see screens.spec.ts for what it needs.
import { expect, test, TypingKeyboard } from "../support";
import { expectDesignPart } from "../support/expect-design";
import { boxOf } from "../support/expect-part";
import { openKeyboardWithoutMarks } from "../support/keyboard-lesson";
import { realScreen } from "../support/real-screen";

/** High and wide enough for the largest keyboard. */
const PAGE = { width: 1280, height: 1000 };
const DENSITY = 2;

/** The frame of each keyboard in the picture, in CSS pixels; the picture ends 4 pixels before that of the ErgoDox. */
const FRAMES = {
  standard: [126, 67, 914, 334],
  dactyl_3x5: [1288, 67, 858, 367],
  dactyl_3x6: [96, 521, 974, 367],
  dactyl_4x6: [1230, 521, 974, 425],
  totem: [130, 1033, 906, 337],
  corne_3x5: [1320, 1033, 794, 339],
  corne_3x6: [128, 1459, 910, 339],
  ferris_sweep: [1336, 1459, 762, 336],
  lily58: [118, 1885, 930, 391],
  sofle: [1262, 1885, 910, 387],
  kyria: [88, 2363, 990, 350],
  ergodox: [1130, 2363, 1170, 480],
  moonlander: [18, 2930, 1130, 455],
  planck: [1347, 2930, 740, 276],
} as const;
const WHOLE_ERGODOX = 1174;

test.use(realScreen(PAGE, DENSITY));

for (const theme of ["light", "dark"] as const) {
  test.describe(`Every keyboard, ${theme}`, () => {
    test.use({ colorScheme: theme });

    for (const [keyboard, [x, y, width, height]] of Object.entries(FRAMES)) {
      test(`${keyboard} looks as agreed`, async ({ page }, info) => {
        await openKeyboardWithoutMarks(page, keyboard);
        await page.mouse.move(0, 0);
        const { frame, next } = new TypingKeyboard(page);
        await expect(next).toHaveCount(0);
        const box = await boxOf(frame);
        expect([box.width, box.height]).toEqual([keyboard === "ergodox" ? WHOLE_ERGODOX : width, height]);
        const part = { x: x * DENSITY, y: y * DENSITY, width: width * DENSITY, height: height * DENSITY };
        const picture = `keyboard/every-${theme}.design.png`;
        await expectDesignPart(page, info, { picture, part }, { x: box.x, y: box.y, width, height });
      });
    }
  });
}
