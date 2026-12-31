import type { Page } from "@playwright/test";
import { expect, PracticePage, StepsPage, test, TypingPage, WeakSpotReport } from "./support";

/** Twelve times "their ": enough samples of its letters and combinations. */
const TWELVE_WORDS = 72;
/** At least 14 numbers of up to 4 digits: enough samples of the digit. */
const SOME_NUMBERS = 70;

/** Every "h" is a mistake. */
const withoutH = (text: string) => text.replaceAll("th", "tx");
/** The first digit of every number is a mistake. */
const withWrongDigits = (text: string) => text.replaceAll(/\b7/g, "8");

/** The report after a first test of "their" with every "h" mistyped. */
async function reportAfterMistakes(page: Page): Promise<WeakSpotReport> {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.finishWithMistakes(TWELVE_WORDS, withoutH);
  return new WeakSpotReport(page);
}

test.use({ words: ["their"] });

test("Report after a test", async ({ page }) => {
  const report = await reportAfterMistakes(page);
  await expect(report.spot("h")).toContainText("0 %");
  await expect(report.kind("Numbers and symbols")).toContainText("Too few samples yet. Type more tests.");
  const practice = new PracticePage(page);
  await practice.openAgain();
  await practice.choose("Numbers");
  await practice.item("7").click();
  await practice.start();

  await new TypingPage(page).finishWithMistakes(SOME_NUMBERS, withWrongDigits);

  await expect(report.kind("Letters")).toContainText("h");
  await expect(report.spot("th")).toBeVisible();
  await expect(report.spot("their")).toBeVisible();
  await expect(report.spot("7")).toBeVisible();
  await expect(page.getByRole("list", { name: "Mixed up" })).toContainText("h → x");
});

test("One spot of the report", async ({ page, trainer }) => {
  const report = await reportAfterMistakes(page);

  await report.spot("th").click();

  await expect(page.getByText("Practice: th", { exact: true })).toBeVisible();
  const typing = new TypingPage(page);
  await expect(typing.timeLeft).toHaveText("5:00");
  expect(await new StepsPage(page).line()).toMatch(/^[th ]+$/);
  await typing.typeRight(3);
  await expect
    .poll(async () => (await trainer.journal()).findLast(({ type }) => type === "test_started"))
    .toMatchObject({ mode: "practice", steps: { spots: [{ what: "combinations", name: "th" }] } });
});

test("All listed spots", async ({ page }) => {
  const report = await reportAfterMistakes(page);
  await expect(report.spot("th")).toBeVisible();
  const listed = await report.combinations();
  expect(listed.slice(0, 2)).toEqual(["he", "th"]);

  await report.practiseAll.click();

  await expect(page.getByText(`Practice: ${listed.join(" ")}`, { exact: true })).toBeVisible();
  await expect(new TypingPage(page).timeLeft).toHaveText("5:00");
});
