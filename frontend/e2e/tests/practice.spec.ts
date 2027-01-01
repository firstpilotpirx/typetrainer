import { expect, PracticePage, test, TypingPage } from "./support";

const HOME_ROW = { what: "letters", group: "home-row", chosen: [], capitals: false };

/** The groups of the warm-up that hold a letter outside the home row. */
function foreign(text: string): string[] {
  return text
    .split(" ")
    .slice(0, 5)
    .filter((group) => !/^[asdfghjkl]{4}$/.test(group));
}

/** The words of an answer to the wish for a test. */
function textOf(answer: unknown): string[] {
  if (typeof answer !== "object" || answer === null || !("words" in answer) || !Array.isArray(answer.words)) {
    throw new Error("the answer holds no words");
  }
  return answer.words.map(String);
}

test("New practice text", async ({ page, trainer }) => {
  const practice = new PracticePage(page);
  const typing = new TypingPage(page);
  await practice.open();
  await practice.choose("Home row");
  await practice.start();
  await expect(page.getByText("Practice: home row")).toBeVisible();
  const first = await typing.letters();
  expect(foreign(first)).toEqual([]);
  await typing.typeRight(3);
  await expect(typing.timeLeft).not.toHaveText("1:00");

  await page.keyboard.press("Tab");

  await expect.poll(() => typing.letters()).not.toBe(first);
  expect(foreign(await typing.letters())).toEqual([]);
  await expect(typing.timeLeft).toHaveText("1:00");
  await expect(page.getByText("Practice: home row")).toBeVisible();
  await expect
    .poll(async () => (await trainer.journal()).at(0))
    .toMatchObject({ type: "test_started", mode: "practice", practice: HOME_ROW });
});

test("Wrong letter in practice", async ({ page }) => {
  const practice = new PracticePage(page);
  const typing = new TypingPage(page);
  await practice.open();
  await practice.choose("Home row");
  await practice.start();
  await typing.typeRight(1);

  // No letter of the home row.
  await typing.type("x");

  expect(await typing.looks(3)).toEqual(["right", "wrong", "current"]);
  expect(await typing.lettersBelow(3)).toEqual(["", "x", ""]);
});

test("Back to the choice", async ({ page }) => {
  const practice = new PracticePage(page);
  const typing = new TypingPage(page);
  await practice.open();
  await practice.choose("Combinations");
  await practice.choose("3 letters");
  await practice.item("ing").click();
  await practice.start();
  await typing.typeRight(3);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();

  await practice.openAgain();

  await expect(typing.figure("Speed")).toHaveCount(0);
  await practice.expectChosen("Combinations", "3 letters", "ing");
});

test("Brackets", async ({ page }) => {
  const practice = new PracticePage(page);
  const typing = new TypingPage(page);
  await practice.open();
  await practice.choose("Symbols");
  await practice.choose("Brackets");
  const answered = page.waitForResponse("**/api/timed-tests");

  await practice.start();

  const words = textOf(await (await answered).json());
  const warmUp = words.slice(0, 20);
  const later = words.slice(20);
  expect(warmUp.filter((word) => !/^[()[\]{}<>]{4}$/.test(word))).toEqual([]);
  expect(later.length).toBeGreaterThan(100);
  expect(later.filter((word) => !/^(\(.+\)|\[.+\]|\{.+\}|<.+>)$/.test(word))).toEqual([]);
  await typing.typeRight(5);
  expect(await typing.looks(6)).toEqual(["right", "right", "right", "right", "right", "current"]);
});
