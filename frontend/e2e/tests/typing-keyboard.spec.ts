import type { Page } from "@playwright/test";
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
import { boxOf } from "./support/expect-part";

/** The letters that stand in the home row of Colemak. */
const COLEMAK_HOME_ROW = /^[arstdhneio]+$/;
const PLANCK_KEYS = 47;

/** Opens the mix of the home row with the keyboard below its text. */
async function openLesson(page: Page): Promise<TypingKeyboard> {
  const courses = new CoursesPage(page);
  const keyboard = new TypingKeyboard(page);
  await courses.open();
  await courses.start("home row mix");
  await expect(keyboard.picture).toHaveCount(0);
  await keyboard.turnOn();
  return keyboard;
}

/** Opens a test with the keyboard below its text. */
async function openTest(page: Page): Promise<TypingKeyboard> {
  await new TypingPage(page).open();
  const keyboard = new TypingKeyboard(page);
  await keyboard.turnOn();
  return keyboard;
}

test("Keyboard turned on in a lesson", async ({ page }) => {
  const keyboard = await openLesson(page);

  await keyboard.chooseShape("Totem");
  await keyboard.chooseLayout("Colemak");

  await expect(keyboard.half("Left half")).toHaveText(/^qwfpgarstdzxcvb/);
  const text = await boxOf(new TypingPage(page).text);
  expect((await boxOf(keyboard.picture)).y).toBeGreaterThan(text.y + text.height);
});

test("Turned on while typing", async ({ page }) => {
  await page.clock.install();
  const courses = new CoursesPage(page);
  const typing = new TypingPage(page);
  await courses.open();
  await courses.start("home row mix");
  const letters = await typing.letters();
  await typing.typeRight(3);
  await page.clock.fastForward(20_000);

  await new TypingKeyboard(page).turnOn();

  expect(await typing.letters()).toBe(letters);
  expect(await typing.looks(4)).toEqual(["right", "right", "right", "current"]);
  await page.clock.fastForward(12_000);
  await expect(typing.timePassed).toHaveText(/^3\d$/);
  await typing.typeRight(1);
  expect(await typing.looks(5)).toEqual(["right", "right", "right", "right", "current"]);
});

test("Keyboard still on after a restart", async ({ page, trainer }) => {
  await openLesson(page);

  await trainer.stop();
  await trainer.start();

  const courses = new CoursesPage(page);
  const keyboard = new TypingKeyboard(page);
  await courses.open();
  await courses.start("home row mix");
  await expect(keyboard.picture).toBeVisible();
});

test("Chosen in a lesson", async ({ page, trainer }) => {
  await trainer.remember(typedEarlier(1, 3));
  const keyboard = await openLesson(page);
  const typing = new TypingPage(page);
  const letters = await typing.letters();

  await keyboard.chooseShape("Corne 3×6");

  await expect(keyboard.half("Left half")).toBeVisible();
  expect(await typing.letters()).toBe(letters);
  await new StatisticsPage(page).open();
  await expect(new KeyboardMap(page).shape).toHaveValue("corne_3x6");
});

test("Layout picked in a mix of letters", async ({ page, trainer }) => {
  const keyboard = await openLesson(page);
  const steps = new StepsPage(page);
  const foreign = async () =>
    (await steps.line())
      .trim()
      .split(" ")
      .filter((word) => !COLEMAK_HOME_ROW.test(word));
  expect(await foreign()).not.toEqual([]);

  await keyboard.chooseLayout("Colemak");

  await expect.poll(foreign).toEqual([]);
  await expect(keyboard.picture.getByRole("group", { name: "Rows" })).toContainText("qwfpgjluy;");
  await new TypingPage(page).typeRight(1);
  await expect
    .poll(async () => (await trainer.journal()).at(0))
    .toMatchObject({ type: "test_started", steps: { layout: "colemak", lesson: { mix: "home-row" } } });
});

test.describe("The text begins with “their”", () => {
  test.use({ words: ["their"] });

  test("Typing right after a choice", async ({ page }) => {
    const keyboard = await openTest(page);
    const typing = new TypingPage(page);

    await keyboard.chooseShape("Planck");
    await page.keyboard.press("t");

    expect(await typing.looks(2)).toEqual(["right", "current"]);
    await expect(keyboard.picture.getByRole("group", { name: "Rows" }).locator("> *")).toHaveCount(PLANCK_KEYS);
    await expect(keyboard.shape).toHaveCount(0);
    await page.keyboard.press("Tab");
    await expect(keyboard.shape).toHaveValue("planck");
  });

  test("Next letter", async ({ page }) => {
    const keyboard = await openTest(page);
    await expect(keyboard.next).toHaveText(["t"]);

    await page.keyboard.press("t");

    await expect(keyboard.next).toHaveText(["h"]);
  });

  test("Right key held", async ({ page }) => {
    const keyboard = await openTest(page);

    await page.keyboard.down("t");

    await expect(keyboard.held("right")).toHaveText(["t"]);
    await expect(keyboard.held("wrong")).toHaveCount(0);
  });

  test("Key released", async ({ page }) => {
    const keyboard = await openTest(page);
    await page.keyboard.down("t");
    await expect(keyboard.held("right")).toHaveText(["t"]);

    await page.keyboard.up("t");

    await expect(keyboard.held("right")).toHaveCount(0);
  });
});

for (const [where, open] of [
  ["a test", openTest],
  ["a lesson", openLesson],
] as const) {
  test(`Nothing moves at the first letter of ${where} with the keyboard`, async ({ page }) => {
    const keyboard = await open(page);
    const typing = new TypingPage(page);
    const hint = page.getByRole("paragraph").filter({ hasText: "finish" });
    const places = async () => [await boxOf(typing.text), await boxOf(hint), await boxOf(keyboard.picture)];
    const before = await places();

    await typing.typeRight(1);

    await expect(typing.enterSwitch).toHaveCount(0);
    expect(await places()).toEqual(before);
  });
}
