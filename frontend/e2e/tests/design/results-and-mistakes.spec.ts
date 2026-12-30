// The agreed pictures of the results, the weak spots under them and practice by mistakes; see screens.spec.ts for what they need.
import { expect, PracticePage, test, TypingPage, WeakSpotReport } from "../support";
import { expectDesignRows } from "../support/expect-design";
import { answerAsInTheDesign } from "../support/mock-answers";
import { openAsInTheDesign } from "../support/open-as-in-the-design";
import { realScreen } from "../support/real-screen";

/** High enough for the whole report. */
const PAGE = { width: 1280, height: 1300 };
const DENSITY = 2;
/** The heights of the pictures, in their own pixels. */
const RESULTS_HEIGHT = 720;
const REPORT_HEIGHT = 2518;

test.use(realScreen(PAGE, DENSITY));

for (const [theme, mistakesHeight] of [
  ["light", 670],
  ["dark", 679],
] as const) {
  test.describe(`Results and mistakes, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("the results look as agreed", async ({ page }, info) => {
      await openAsInTheDesign(page);
      await page.keyboard.press("Escape");
      await expect(new TypingPage(page).figure("Speed")).toBeVisible();
      const rows = { top: 0, height: RESULTS_HEIGHT };
      await expectDesignRows(page, info, `results-screen/results-${theme}.design.png`, rows);
    });

    test("the report looks as agreed", async ({ page }, info) => {
      await openAsInTheDesign(page, true);
      await page.keyboard.press("Escape");
      await expect(new WeakSpotReport(page).practiseAll).toBeVisible();
      const rows = { top: 0, height: REPORT_HEIGHT };
      await expectDesignRows(page, info, `results-screen/weak-spots-${theme}.design.png`, rows);
    });

    test("My mistakes look as agreed", async ({ page }, info) => {
      await answerAsInTheDesign(page);
      const practice = new PracticePage(page);
      await practice.open();
      for (const choice of ["Combinations", "3 letters", "My mistakes"]) await practice.choose(choice);
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: mistakesHeight };
      await expectDesignRows(page, info, `practice-screen/mistakes-${theme}.design.png`, rows);
    });
  });
}
