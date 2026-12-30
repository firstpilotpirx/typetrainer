import type { Page } from "@playwright/test";
import { expect, KeyboardMap, StatisticsPage, test, typedEarlier, TypingPage } from "./support";

test.use({ words: ["their"] });

/** Twelve times "their ": enough samples of its letters. */
const TWELVE_WORDS = 72;

/** Opens the statistics of a user who mistyped 3 of 12 times "h". */
async function openStatistics(page: Page): Promise<KeyboardMap> {
  await new TypingPage(page).open();
  await new StatisticsPage(page).open();
  return new KeyboardMap(page);
}

async function pickDactyl(keyboard: KeyboardMap): Promise<void> {
  await keyboard.chooseShape("Dactyl 3×5");
  await keyboard.chooseLayout("Colemak");
}

async function expectDactyl(keyboard: KeyboardMap): Promise<void> {
  await expect(keyboard.shape).toHaveValue("dactyl_3x5");
  await expect(keyboard.layout("Colemak")).toBeChecked();
  await expect(keyboard.picture.getByRole("group", { name: "Left half" })).toBeVisible();
}

test("Keyboard of a period", async ({ page, trainer }) => {
  await trainer.remember(typedEarlier(1, 3));
  const keyboard = await openStatistics(page);

  await expect(keyboard.key("h")).toHaveText("h75 %");
  await expect(new StatisticsPage(page).table("Letters")).toContainText("h75 %");
});

test("Same keyboard on both pages", async ({ page, trainer }) => {
  await trainer.remember(typedEarlier(1, 3));
  const keyboard = await openStatistics(page);
  await pickDactyl(keyboard);

  await page.getByRole("button", { name: "Test", exact: true }).click();
  const typing = new TypingPage(page);
  await typing.text.waitFor();
  await typing.typeRight(TWELVE_WORDS);
  await page.keyboard.press("Escape");

  await expect(typing.figure("Speed")).toBeVisible();
  await expectDactyl(keyboard);
});

test("Keyboard kept after a restart", async ({ page, trainer }) => {
  await trainer.remember(typedEarlier(1, 3));
  await pickDactyl(await openStatistics(page));

  await trainer.stop();
  await trainer.start();

  await expectDactyl(await openStatistics(page));
});

test("Practice from the keyboard", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.begin(TWELVE_WORDS);
  await page.keyboard.press("Escape");

  await new KeyboardMap(page).key("h").click();

  await expect(page.getByText("Practice: h", { exact: true })).toBeVisible();
  await expect(typing.timeLeft).toHaveText("1:00");
});
