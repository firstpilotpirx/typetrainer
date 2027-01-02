import type { Page } from "@playwright/test";
import { CoursesPage, expect, KeyboardMap, StatisticsPage, StepsPage, test, typedEarlier, TypingPage } from "./support";

/** Every step takes the two lines that were ready too, the last one only its first line. */
const LINES_OF_A_LESSON = 10;

/** The words that hold a letter outside the home row. */
const foreign = (text: string) => text.split(" ").filter((word) => !/^[asdfghjkl]*$/.test(word));

test("Places", async ({ page }) => {
  await new TypingPage(page).open();

  const menu = page.getByRole("navigation", { name: "Places" });

  await expect(menu.getByRole("button")).toHaveText(["Test", "Courses", "Repeat", "Statistics"]);
});

test("Last step passed", async ({ page, trainer }) => {
  const courses = new CoursesPage(page);
  const steps = new StepsPage(page);
  await courses.open();
  await expect(courses.course("Letters")).toContainText("0 of 32 passed");
  await courses.start("b");
  await expect(steps.currentStep).toContainText("Keys");
  await steps.typeLines(LINES_OF_A_LESSON - 1);
  await expect(steps.currentStep).toContainText("Mixed");

  await steps.typeLine();

  await expect(courses.reached).toHaveText(["bPassed100 % → 100 %"]);
  const journal = await trainer.journal();
  expect(journal.at(0)).toMatchObject({ steps: { lesson: { capitals: false } }, seconds: 3600 });
  expect(journal.at(-1)).toMatchObject({ type: "test_finished" });
  await page.getByRole("button", { name: "Next lesson: f" }).click();
  await expect(page.getByText("Lesson: f", { exact: true })).toBeVisible();
});

test("Back to the courses", async ({ page }) => {
  const courses = new CoursesPage(page);
  const steps = new StepsPage(page);
  await courses.open();
  await courses.course("N-grams").click();
  await expect(courses.lesson("er")).toContainText("new");
  await courses.start("er");
  await steps.typeLine();
  await page.keyboard.press("Escape");
  await expect(courses.reached).toContainText(["Stopped at N-grams"]);

  await courses.openAgain();

  await expect(courses.reached).toHaveCount(0);
  await expect(courses.course("N-grams")).toHaveAttribute("aria-pressed", "true");
  await expect(courses.lesson("er")).toContainText("step 2/4");
});

test("New practice text", async ({ page, trainer }) => {
  const courses = new CoursesPage(page);
  const typing = new TypingPage(page);
  const title = page.getByText("Lesson: home row mix");
  await courses.open();
  await courses.start("home row mix");
  await expect(title).toBeVisible();
  const first = await typing.letters();
  await typing.typeRight(3);
  await expect(typing.timePassed).not.toHaveText("0");

  await page.keyboard.press("Tab");

  await expect.poll(() => typing.letters()).not.toBe(first);
  await expect(typing.timePassed).toHaveText("0");
  await expect(title).toBeVisible();
  expect(foreign(await new StepsPage(page).line())).toEqual([]);
  await expect
    .poll(async () => (await trainer.journal()).at(0))
    .toMatchObject({ type: "test_started", mode: "practice", steps: { lesson: { mix: "home-row" } } });
});

test("Wrong letter in practice", async ({ page }) => {
  const courses = new CoursesPage(page);
  const typing = new TypingPage(page);
  await courses.open();
  await courses.start("home row mix");
  await typing.typeRight(1);

  // No letter of the home row.
  await typing.type("x");

  expect(await typing.looks(3)).toEqual(["right", "wrong", "current"]);
  expect(await typing.lettersBelow(3)).toEqual(["", "x", ""]);
});

test("Brackets", async ({ page }) => {
  const courses = new CoursesPage(page);
  const typing = new TypingPage(page);
  await courses.open();
  await courses.course("Symbols").click();

  await courses.start("brackets mix");

  const words = (await new StepsPage(page).line()).trim().split(" ");
  const carried = words.filter((_, at) => at % 2 === 0);
  expect(carried.filter((word) => !/^(\(.+\)|\[.+\]|\{.+\}|<.+>)$/.test(word))).toEqual([]);
  await typing.typeRight(5);
  expect(await typing.looks(6)).toEqual(["right", "right", "right", "right", "right", "current"]);
});

/** The letters of a text in the order of the alphabet. */
const sorted = (letters: string) =>
  Array.from(letters)
    .toSorted((one, other) => one.localeCompare(other))
    .join("");

/** Statistics shows the keyboard in that layout. */
async function expectInStatistics(page: Page, { layout, homeRow }: { layout: string; homeRow: string }): Promise<void> {
  const keyboard = new KeyboardMap(page);
  await new StatisticsPage(page).open();
  await expect(keyboard.layout(layout)).toBeChecked();
  expect(sorted(await keyboard.homeRow())).toBe(sorted(homeRow));
}

for (const { layout, homeRow, pressed } of [
  { layout: "Colemak", homeRow: "tnseraiodh", pressed: "colemak" },
  { layout: "Dvorak", homeRow: "uhetoansid", pressed: "dvorak" },
]) {
  test(`${layout} picked: the keyboard has the same home row, also after a restart`, async ({ page, trainer }) => {
    await trainer.remember(typedEarlier(1, 3));
    const courses = new CoursesPage(page);
    await courses.open();
    await expect(courses.layout("QWERTY")).toBeChecked();
    await expect(courses.namesOf("Home row")).toHaveText(Array.from("fjdksalgh").concat("mix"));

    await courses.chooseLayout(layout);

    await expect(courses.namesOf("Home row")).toHaveText(Array.from(homeRow).concat("mix"));
    await expectInStatistics(page, { layout, homeRow });

    await trainer.stop();
    await trainer.start();
    await new TypingPage(page).open();
    await expectInStatistics(page, { layout, homeRow });
    await courses.open();
    await expect(courses.layout(layout)).toBeChecked();
    await expect(courses.namesOf("Home row")).toHaveText(Array.from(homeRow).concat("mix"));
    await courses.start("home row mix");
    await new TypingPage(page).typeRight(1);
    await expect
      .poll(async () => (await trainer.journal()).findLast(({ type }) => type === "test_started"))
      .toMatchObject({ steps: { layout: pressed, lesson: { mix: "home-row" } } });
  });
}
