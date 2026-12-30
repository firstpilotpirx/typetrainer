// The agreed pictures of the choice of practice; see screens.spec.ts for what they need.
import { PracticePage, test } from "../support";
import { expectDesignRows } from "../support/expect-design";
import { answerAsInTheDesign } from "../support/mock-answers";
import { realScreen } from "../support/real-screen";

const PAGE = { width: 1280, height: 720 };
const DENSITY = 2;

test.use(realScreen(PAGE, DENSITY));

/** The heights of the pictures, in their own pixels. */
for (const [theme, height] of [
  ["light", 634],
  ["dark", 643],
] as const) {
  test.describe(`Choice of practice, ${theme}`, () => {
    test.use({ colorScheme: theme });

    for (const [picture, kind, group] of [
      ["letters", "Letters", "Home row"],
      ["symbols", "Symbols", "Brackets"],
    ] as const) {
      test(`${picture} look as agreed`, async ({ page }, info) => {
        await answerAsInTheDesign(page);
        const practice = new PracticePage(page);
        await practice.open();
        if (kind === "Letters") await page.getByText("Capitals", { exact: true }).click();
        await practice.choose(kind);
        await practice.choose(group);
        await page.mouse.move(0, 0);
        await expectDesignRows(page, info, `practice-screen/${picture}-${theme}.design.png`, { top: 0, height });
      });
    }
  });
}
