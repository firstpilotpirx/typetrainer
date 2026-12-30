import { expect, PracticePage, StatisticsPage, test, typedEarlier, TypingPage } from "./support";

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

  test(`Nothing leaves the choice of practice ${String(width)} pixels wide`, async ({ page }) => {
    await page.setViewportSize({ width, height: 720 });
    const practice = new PracticePage(page);
    const contentWidth = () => page.evaluate(() => document.documentElement.scrollWidth);
    await practice.open();
    expect(await contentWidth()).toBeLessThanOrEqual(width);

    await practice.choose("Combinations");
    await practice.choose("5 letters");
    expect(await contentWidth()).toBeLessThanOrEqual(width);
    const cut = await page
      .getByRole("group", { name: "Single ones" })
      .evaluate(({ children }) => [...children].some(({ scrollWidth, clientWidth }) => scrollWidth > clientWidth));
    expect(cut).toBe(false);
    await practice.choose("Numbers");
    await practice.choose("Left hand");
    await practice.start();

    expect(await contentWidth()).toBeLessThanOrEqual(width);
    await expect(page.getByText("Practice: numbers of the left hand")).toBeInViewport({ ratio: 1 });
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
  });
}
