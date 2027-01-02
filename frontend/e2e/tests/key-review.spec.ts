import { expect, ReviewPage, StatisticsPage, test, typedEarlier, TypingPage } from "./support";

test.use({ words: ["their"] });

test("Old test", async ({ page, trainer }) => {
  // The trainer learns at its start which tests were finished.
  await trainer.stop();
  await trainer.remember([...typedEarlier(21, 2), ...typedEarlier(1, 0)]);
  await trainer.start();
  await new TypingPage(page).open();
  const statistics = new StatisticsPage(page);
  await statistics.open();
  await statistics.choose("Month");
  await statistics.openView("History");
  await expect(statistics.tests).toHaveCount(2);

  await statistics.tests.last().click();

  const review = new ReviewPage(page);
  await expect(review.text).toContainText("their their their");
  await expect(review.mistakes).toHaveText([/^theirh→x0Left wrong$/, /^theirh→x0Left wrong$/]);
  await expect(review.number("Left wrong")).toContainText("2");
});

test("From the results", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeWithBackspace("t", "x", "heir ");
  await typing.type("txeir ");
  await page.keyboard.press("Escape");
  const review = new ReviewPage(page);

  await review.open.click();

  await expect(review.mistakes).toHaveText([/^theirh→x1Corrected$/, /^theirh→x0Left wrong$/]);
  await expect(review.text).toHaveText("their their");
  await expect(typing.figure("Speed")).toBeHidden();
  await review.back("Results").click();
  await expect(typing.figure("Speed")).toBeVisible();
});
