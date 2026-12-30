// The agreed pictures of the other keyboards; see screens.spec.ts for what they need.
import { KeyboardMap, StatisticsPage, test, TypingPage } from "../support";
import { expectDesignRowsPart } from "../support/expect-design";
import { answerWithKeyboard } from "../support/keyboard-answer";
import { realScreen } from "../support/real-screen";
import { answerWithStatistics } from "../support/statistics-answers";

/** High enough for the largest keyboard. */
const PAGE = { width: 1280, height: 1560 };
const DENSITY = 2;

/** The place of each keyboard in the picture, in its own pixels. */
const BOARDS = [
  { keyboard: "standard", layout: "qwerty", part: { top: 64, height: 711 } },
  { keyboard: "dactyl_3x6", layout: "colemak_dh", part: { top: 839, height: 807 } },
  { keyboard: "dactyl_4x6", layout: "qwerty", part: { top: 1710, height: 923 } },
];

test.use(realScreen(PAGE, DENSITY));

for (const theme of ["light", "dark"] as const) {
  test.describe(`Keyboards, ${theme}`, () => {
    test.use({ colorScheme: theme });

    for (const { keyboard, layout, part } of BOARDS) {
      test(`${keyboard} with ${layout} looks as agreed`, async ({ page }, info) => {
        await answerWithStatistics(page);
        await answerWithKeyboard(page, { keyboard, layout });
        await new TypingPage(page).open();
        await new StatisticsPage(page).open();
        await page.mouse.move(0, 0);
        const box = await new KeyboardMap(page).picture.boundingBox();
        if (box === null) throw new Error("the keyboard is not on the page");
        const rows = { top: Math.round(box.y * DENSITY), height: part.height };
        await expectDesignRowsPart(page, info, { picture: `keyboard/boards-${theme}.design.png`, part }, rows);
      });
    }
  });
}
