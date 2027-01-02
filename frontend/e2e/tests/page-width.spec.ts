import type { Locator, Page } from "@playwright/test";
import {
  CoursesPage,
  expect,
  KeyboardMap,
  StatisticsPage,
  StepsPage,
  test,
  typedEarlier,
  TypingKeyboard,
  TypingPage,
} from "./support";

/** Twelve times "their ": enough samples of its letters. */
const TWELVE_WORDS = 72;
const KEYBOARDS = ["Dactyl 3×5", "Dactyl 3×6", "Dactyl 4×6", "ErgoDox", "Standard"];

/** The widest the page gets with each keyboard. */
async function widestWithKeyboards(page: Page): Promise<number> {
  const keyboard = new KeyboardMap(page);
  const widths: number[] = [];
  for (const name of KEYBOARDS) {
    await keyboard.chooseShape(name);
    await expect(keyboard.key("e")).toBeVisible();
    widths.push(await page.evaluate(() => document.documentElement.scrollWidth));
  }
  return Math.max(...widths);
}

for (const width of [375, 768]) {
  test(`Nothing leaves a page ${String(width)} pixels wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 720 });
    const typing = new TypingPage(page);
    const contentWidth = () => page.evaluate(() => document.documentElement.scrollWidth);
    await typing.open();
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    const line = await typing.text.locator("> div").first().boundingBox();
    expect((line?.x ?? 0) + (line?.width ?? width)).toBeLessThanOrEqual(width);

    await typing.openLengthField();
    await page.keyboard.type("5");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("alert")).toBeInViewport({ ratio: 1 });
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    await page.keyboard.press("Escape");

    await page.keyboard.type("a");
    await page.keyboard.press("Escape");

    await expect(typing.figure("Consistency")).toBeVisible();
    expect(await contentWidth()).toBeLessThanOrEqual(width);
  });

  test(`Nothing leaves the largest keyboard below the text ${String(width)} pixels wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 720 });
    const typing = new TypingPage(page);
    const keyboard = new TypingKeyboard(page);
    const contentWidth = () => page.evaluate(() => document.documentElement.scrollWidth);
    await typing.open();
    await keyboard.turnOn();

    await keyboard.chooseShape("ErgoDox");

    await expect(keyboard.half("Right half")).toBeAttached();
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    await typing.typeRight(1);
    expect(await contentWidth()).toBeLessThanOrEqual(width);
  });

  test(`Nothing leaves the courses ${String(width)} pixels wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 720 });
    const courses = new CoursesPage(page);
    const contentWidth = () => page.evaluate(() => document.documentElement.scrollWidth);
    const isCut = (tiles: Locator) =>
      tiles.evaluateAll((all) => all.some(({ scrollWidth, clientWidth }) => scrollWidth > clientWidth));
    await courses.open();
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    expect(await isCut(courses.courses)).toBe(false);
    for (const layout of ["QWERTY", "Dvorak"])
      await expect(page.getByText(layout, { exact: true })).toBeInViewport({ ratio: 1 });
    for (const part of ["Home row", "Together"]) expect(await isCut(courses.lessonsOf(part))).toBe(false);

    await courses.severalSwitch.click();
    await courses.lesson("f").click();
    await courses.lesson("j").click();
    await expect(courses.startButton).toHaveText("Start 2 lessons");
    expect(await contentWidth()).toBeLessThanOrEqual(width);

    await courses.course("N-grams").click();
    await expect(courses.lesson("5-grams mix")).toBeVisible();
    expect(await isCut(courses.lessonsOf("5-grams"))).toBe(false);
    expect(await contentWidth()).toBeLessThanOrEqual(width);

    await courses.severalSwitch.click();
    await courses.start("5-grams mix");
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    await expect(page.getByText("Lesson: 5-grams mix")).toBeInViewport({ ratio: 1 });
    await new StepsPage(page).typeLine();

    await page.keyboard.press("Escape");
    await expect(courses.reached).toHaveCount(1);
    expect(await contentWidth()).toBeLessThanOrEqual(width);
  });

  test(`Nothing leaves the statistics ${String(width)} pixels wide`, async ({ page, trainer }) => {
    await page.setViewportSize({ width, height: 720 });
    await trainer.remember(typedEarlier(1, 3));
    await new TypingPage(page).open();
    const statistics = new StatisticsPage(page);

    await statistics.open();
    await statistics.spot("e").click();

    await expect(statistics.showEverything).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    expect(await widestWithKeyboards(page)).toBeLessThanOrEqual(width);
  });

  test(`Nothing leaves Repeat ${String(width)} pixels wide`, async ({ page, trainer }) => {
    await page.setViewportSize({ width, height: 720 });
    await trainer.stop();
    await trainer.remember(typedEarlier(1, 3));
    await trainer.start();
    const steps = new StepsPage(page);
    const contentWidth = () => page.evaluate(() => document.documentElement.scrollWidth);
    await steps.open();
    expect(await contentWidth()).toBeLessThanOrEqual(width);

    await steps.start("All");
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    await steps.typeLine();
    await expect(steps.lastLine).toBeVisible();
    for (const step of await steps.steps.all()) await expect(step).toBeInViewport({ ratio: 1 });
    expect(await contentWidth()).toBeLessThanOrEqual(width);

    await page.keyboard.press("Escape");
    await expect(steps.trained).toHaveCount(1);
    expect(await contentWidth()).toBeLessThanOrEqual(width);
  });

  test.describe("The report", () => {
    test.use({ words: ["their"] });

    test(`Nothing leaves the report ${String(width)} pixels wide`, async ({ page }) => {
      await page.setViewportSize({ width, height: 720 });
      await new TypingPage(page).begin(TWELVE_WORDS);

      await page.keyboard.press("Escape");

      await expect(new KeyboardMap(page).picture).toBeVisible();
      expect(await widestWithKeyboards(page)).toBeLessThanOrEqual(width);
    });
  });
}
