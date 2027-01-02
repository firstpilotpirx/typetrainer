// The agreed pictures of the statistics; see screens.spec.ts for what they need.
import { expect, StatisticsPage, test, TypingPage } from "../support";
import { expectDesignRows } from "../support/expect-design";
import { realScreen } from "../support/real-screen";
import { answerWithStatistics } from "../support/statistics-answers";

/** High enough for the keyboard and the first rows of the tables. */
const PAGE = { width: 1280, height: 1620 };
const DENSITY = 2;
/** The whole picture, in its own pixels. */
const ROWS = { top: 0, height: 3176 };

test.use(realScreen(PAGE, DENSITY));

for (const theme of ["light", "dark"] as const) {
  test.describe(`Statistics, ${theme}`, () => {
    test.use({ colorScheme: theme });

    test("the statistics of a month look as agreed", async ({ page }, info) => {
      await answerWithStatistics(page);
      await new TypingPage(page).open();
      await new StatisticsPage(page).open();
      await page.mouse.move(0, 0);
      await expectDesignRows(page, info, `statistics-screen/statistics-${theme}.design.png`, ROWS);
    });

    test("one combination looks as agreed", async ({ page }, info) => {
      await answerWithStatistics(page);
      await new TypingPage(page).open();
      const statistics = new StatisticsPage(page);
      await statistics.open();
      await statistics.spot("th").click();
      await expect(statistics.showEverything).toBeVisible();
      await statistics.figure("Accuracy").click();
      await page.mouse.move(0, 0);
      await expectDesignRows(page, info, `statistics-screen/picked-${theme}.design.png`, ROWS);
    });
  });
}
