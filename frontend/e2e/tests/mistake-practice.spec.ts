import { expect, StepsPage, test, typedEarlier, TypingPage } from "./support";

/** The "h" of a quarter of the words was wrong: the one weak letter. */
const WEAK_H = typedEarlier(1, 3);
/** A line that ends brings the one after the two that are ready. */
const LINES_TO_NEXT_STEP = 3;

/** The keys of "h" and "x", its partner, are the whole first line. */
const IN_NO_LINE = "z";

/** How many percent of a line are right when one letter was wrong at first. */
const withOneMistake = (line: string) => Math.round(((line.length - 1) / line.length) * 100);

test.beforeEach(async ({ trainer }) => {
  await trainer.stop();
  await trainer.remember(WEAK_H);
  await trainer.start();
});

test("Two modes", async ({ page }) => {
  const steps = new StepsPage(page);

  await steps.open();

  await expect(steps.mistakes("Letters")).toHaveText(["h75 %"]);
  await expect(steps.mistakes("Words")).toHaveText(["their75 %"]);
  await expect(steps.kinds.getByRole("radio", { name: "All" })).toBeChecked();
  await expect(page.getByRole("radiogroup")).toHaveCount(1);
  await expect(page.getByRole("main").getByRole("button")).toHaveText(["Start"]);
});

test("Back to the choice", async ({ page }) => {
  const steps = new StepsPage(page);
  await steps.open();
  await steps.start("Letters");
  await steps.typeLine();
  await page.keyboard.press("Escape");
  await expect(steps.trained).toHaveCount(1);

  await steps.openAgain();

  await expect(new TypingPage(page).figure("Speed")).toHaveCount(0);
  await expect(steps.kinds.getByRole("radio", { name: "Letters" })).toBeChecked();
});

test("Line typed well", async ({ page, trainer }) => {
  const steps = new StepsPage(page);
  await steps.open();
  await steps.start("Letters");
  await steps.typeLine();
  await expect(steps.currentStep).toContainText("Keys");

  await steps.typeLines(LINES_TO_NEXT_STEP - 1);

  await expect(steps.currentStep).toContainText("Combinations");
  const added = (await trainer.journal()).filter(({ type }) => type === "line_added");
  expect(added.at(0)).toMatchObject({ what: "letters", name: "h", step: "combinations" });
  expect(await steps.line()).toBe(`${[added.at(0)?.["words"]].flat().join(" ")} `);
});

test("Step on the screen", async ({ page }) => {
  const steps = new StepsPage(page);
  await steps.open();
  await steps.start("Letters");

  await steps.typeLines(2 * LINES_TO_NEXT_STEP);

  await expect(page.getByText("h", { exact: true }).first()).toBeVisible();
  await expect(steps.steps).toHaveText([/Keys, done$/, /Combinations, done$/, /Words, current$/, /Mixed, waiting$/]);
  await expect(steps.currentStep).toHaveText(/Words/);
});

test("Last line", async ({ page }) => {
  const steps = new StepsPage(page);
  await steps.open();
  await steps.start("Letters");

  const line = await steps.typeLine(IN_NO_LINE);

  await expect(steps.lastLine).toContainText(`Last line ${String(withOneMistake(line))} %`);
});
