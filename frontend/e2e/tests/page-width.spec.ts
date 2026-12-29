import { expect, test, TypingPage } from "./support";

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
}
