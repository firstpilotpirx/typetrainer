// The agreed pictures of the choice of practice; see screens.spec.ts for what they need.
import { PracticePage, test } from "../support";
import { expectDesignRows } from "../support/expect-design";
import { answerAsInTheDesign } from "../support/mock-answers";

const PAGE = { width: 1280, height: 720 };
/** The space of a picture above the choice, in CSS pixels. */
const ABOVE = 24;
const DENSITY = 3;
/** The height of a picture, in its own pixels. */
const HEIGHT = 679;

// A screen of that density, as the pictures were made on: an emulated one puts every edge at a whole CSS pixel.
test.use({
  viewport: null,
  deviceScaleFactor: async ({}, use) => use(undefined),
  launchOptions: {
    args: [
      `--force-device-scale-factor=${String(DENSITY)}`,
      `--window-size=${String(PAGE.width)},${String(PAGE.height)}`,
    ],
  },
});

for (const theme of ["light", "dark"] as const) {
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
        const box = await practice.kinds.boundingBox();
        if (box === null) throw new Error("the choice is not on the page");
        const rows = { top: Math.round((box.y - ABOVE) * DENSITY), height: HEIGHT };
        await page.mouse.move(0, 0);
        await expectDesignRows(page, info, `practice-screen/${picture}-${theme}.design.png`, rows);
      });
    }
  });
}
