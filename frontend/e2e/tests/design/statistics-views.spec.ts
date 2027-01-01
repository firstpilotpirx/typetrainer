// The agreed pictures of the weak spots, the history and the review of a test; see screens.spec.ts for what they need.
import { expect, ReviewPage, StatisticsPage, test, TypingPage } from "../support";
import { expectDesignRows } from "../support/expect-design";
import { realScreen } from "../support/real-screen";
import { answerWithStatistics } from "../support/statistics-answers";

/** High enough for the highest of them. */
const PAGE = { width: 1280, height: 1300 };
const DENSITY = 3;
/** The heights of the pictures, in their own pixels. */
const WEAK_HEIGHT = 3584;
const HISTORY_HEIGHT = 2098;
const REVIEW_HEIGHT = 2328;

test.use(realScreen(PAGE, DENSITY));

for (const theme of ["light", "dark"] as const) {
  test.describe(`Views of the statistics, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test.beforeEach(async ({ page }) => {
      await answerWithStatistics(page);
      await new TypingPage(page).open();
      await new StatisticsPage(page).open();
    });

    test("the weak spots look as agreed", async ({ page }, info) => {
      await new StatisticsPage(page).openView("Weak spots");
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: WEAK_HEIGHT };
      await expectDesignRows(page, info, `statistics-screen/weak-${theme}.design.png`, rows);
    });

    test("the history looks as agreed", async ({ page }, info) => {
      await new StatisticsPage(page).openView("History");
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: HISTORY_HEIGHT };
      await expectDesignRows(page, info, `statistics-screen/history-${theme}.design.png`, rows);
    });

    test("the review of a test looks as agreed", async ({ page }, info) => {
      const statistics = new StatisticsPage(page);
      await statistics.openView("History");
      await statistics.tests.first().click();
      await expect(new ReviewPage(page).text).toBeVisible();
      await page.mouse.move(0, 0);
      const rows = { top: 0, height: REVIEW_HEIGHT };
      await expectDesignRows(page, info, `review-screen/review-${theme}.design.png`, rows);
    });
  });
}
