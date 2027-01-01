import type { Page } from "@playwright/test";
import { expect, StatisticsPage, test, typedEarlier, TypingPage } from "./support";

test.use({ words: ["their"] });

/** Types some letters of a new text and finishes the test. */
async function finishTest(page: Page): Promise<void> {
  const typing = new TypingPage(page);
  await typing.text.waitFor();
  await typing.typeRight(6);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();
}

test("Opened without a test before", async ({ page, trainer }) => {
  await trainer.remember([...typedEarlier(9, 0), ...typedEarlier(1, 0)]);
  await new TypingPage(page).open();
  const statistics = new StatisticsPage(page);

  await statistics.open();

  await expect(statistics.count).toHaveText("2 tests");
  await expect(statistics.figure("Speed")).toContainText("60wpm");
  await expect(statistics.figure("Accuracy")).toContainText("100%");
  await expect(statistics.figure("Consistency")).toBeVisible();
  await expect(statistics.progress).toHaveAccessibleName(
    /^Speed, [A-Z][a-z]{2} \d+: 60 wpm, [A-Z][a-z]{2} \d+: 60 wpm$/,
  );
  await expect(statistics.table("Letters")).toContainText("h100 %");
  await expect(statistics.table("Combinations")).toContainText("th100 %");
  await expect(statistics.table("Words")).toContainText("their100 %");
});

test("A new test counts at once", async ({ page }) => {
  const statistics = new StatisticsPage(page);
  await page.goto("/");
  await finishTest(page);
  await statistics.open();
  await statistics.choose("Day");
  await expect(statistics.count).toHaveText("1 test");
  await page.getByRole("button", { name: "Test", exact: true }).click();
  await finishTest(page);

  await statistics.open();

  await expect(statistics.count).toHaveText("2 tests");
  await expect(page.getByRole("radio", { name: "Day" })).toBeChecked();
});

test("One combination", async ({ page, trainer }) => {
  await trainer.remember([...typedEarlier(9, 6), ...typedEarlier(1, 0)]);
  await new TypingPage(page).open();
  const statistics = new StatisticsPage(page);
  await statistics.open();
  await statistics.figure("Accuracy").click();
  await expect(statistics.figure("Accuracy")).toContainText("96%");

  await statistics.spot("th").click();

  await expect(page.getByRole("heading", { name: "Accuracy th", exact: true })).toBeVisible();
  await expect(statistics.figure("Accuracy")).toContainText("75%");
  await expect(statistics.progress).toHaveAccessibleName(/^Accuracy, .+: 50 %, .+: 100 %$/);
  await statistics.showEverything.click();
  await expect(statistics.figure("Accuracy")).toContainText("96%");
});

test("Learned letter", async ({ page, trainer }) => {
  await trainer.remember([...typedEarlier(40, 6), ...typedEarlier(9, 0), ...typedEarlier(5, 0), ...typedEarlier(1, 0)]);
  await new TypingPage(page).open();
  const statistics = new StatisticsPage(page);
  await statistics.open();

  await statistics.openView("Weak spots");

  await expect(statistics.weakSpot("h")).toHaveText("h50 %100 %✓ Learned");
  await expect(page.getByRole("button", { name: /^Letters/ })).toContainText("✓ 1 learned");
});
