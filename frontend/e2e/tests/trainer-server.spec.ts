import type { Page } from "@playwright/test";
import { CoursesPage, expect, openPlace, StatisticsPage, test, TypingPage } from "./support";

/** Counts how often the page was loaded from now on. */
function countLoads(page: Page): () => number {
  let loads = 0;
  page.on("load", () => {
    loads += 1;
  });
  return () => loads;
}

/** Waits until the page heard the status and had the time to act on it: it asks again. */
async function hearStatus(page: Page): Promise<void> {
  await page.waitForResponse("**/api/status");
  await page.waitForResponse("**/api/status");
}

/** Waits until the page knows its version, then lets the status tell another one, as after a release. */
async function release(page: Page): Promise<void> {
  await page.waitForResponse("**/api/status");
  await page.route("**/api/status", (route) =>
    route.fulfill({ json: { name: "typetrainer", version: "999.0.0", typing: false } }),
  );
}

test("Page opened", async ({ page }) => {
  const complaints: string[] = [];
  page.on("console", (message) => complaints.push(message.text()));
  page.on("pageerror", (error) => complaints.push(error.message));
  const typing = new TypingPage(page);

  await page.goto("/");

  await expect(page).toHaveTitle("typetrainer");
  await expect(typing.timeLeft).toHaveText("1:00");
  await expect(typing.text).toHaveText(/^[a-z ]+$/);
  const words = (await typing.letters()).trimEnd().split(" ");
  expect(words.filter((word) => word === "")).toEqual([]);
  expect((await typing.looks(3)).join(" ")).toBe("current coming coming");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(complaints).toEqual([]);
});

test("No network", async ({ page, trainer }) => {
  const foreign: string[] = [];
  await page.route("**/*", async (route) => {
    const url = route.request().url();
    if (url.startsWith(`${trainer.url}/`)) {
      await route.continue();
      return;
    }
    foreign.push(url);
    await route.abort("internetdisconnected");
  });
  const failed: string[] = [];
  page.on("requestfailed", (request) => failed.push(request.url()));
  page.on("response", (response) => {
    if (!response.ok()) failed.push(response.url());
  });
  const typing = new TypingPage(page);

  await typing.open();
  await typing.typeRight(5);
  await page.keyboard.press("Escape");

  await expect(typing.figure("Accuracy")).toContainText("100");
  await expect(page.getByRole("img", { name: /Speed during the test/ })).toBeVisible();
  const fonts = await page.evaluate(async () => (await document.fonts.load('32px "JetBrains Mono Variable"')).length);
  expect(fonts).toBeGreaterThan(0);
  expect(foreign).toEqual([]);
  expect(failed).toEqual([]);
});

test("The trainer stopped while the page is open", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(3);

  await trainer.stop();

  await expect(typing.silent).toContainText("typetrainer serve");
  expect(await typing.looks(4)).toEqual(["right", "right", "right", "current"]);
  await typing.typeRight(1);
  expect(await typing.looks(5)).toEqual(["right", "right", "right", "right", "current"]);
});

test("The trainer is back", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(2);
  await expect.poll(async () => (await trainer.journal()).length).toBe(5);
  await trainer.stop();
  await expect(typing.silent).toBeVisible();
  await typing.typeRight(3);

  await trainer.start();

  await expect(typing.silent).toHaveCount(0);
  expect(await typing.looks(6)).toEqual(["right", "right", "right", "right", "right", "current"]);
  await expect
    .poll(async () => (await trainer.journal()).filter(({ type }) => type === "key").map(({ seq }) => seq))
    .toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Accuracy")).toContainText("100");
});

test("The trainer is back before the first letter", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await trainer.stop();
  await trainer.start();

  const typed = await typing.typeRight(4);

  await page.keyboard.press("Escape");
  await expect(typing.figure("Accuracy")).toContainText("100");
  const presses = (await trainer.journal()).filter(({ kind }) => kind === "press");
  expect(presses.map(({ typed }) => typed).join("")).toBe(typed);
});

test("A new text asked for while the trainer is stopped comes when it is back", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const before = await typing.letters();
  await trainer.stop();
  await page.keyboard.press("Tab");
  await expect(typing.silent).toBeVisible();

  await trainer.start();

  await expect(typing.silent).toHaveCount(0);
  await expect.poll(() => typing.letters()).not.toBe(before);
  expect((await typing.looks(1)).join("")).toBe("current");
});

test("Nothing under way", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const loads = countLoads(page);

  await release(page);

  await expect.poll(loads).toBe(1);
  await expect(typing.text).toBeVisible();
  await hearStatus(page);
  expect(loads()).toBe(1);
});

test("Same place after the reload", async ({ page }) => {
  const typing = new TypingPage(page);
  const courses = new CoursesPage(page);
  const statistics = new StatisticsPage(page);
  await typing.open();
  await statistics.open();
  await statistics.choose("Year");
  await courses.openAgain();
  await courses.course("Combinations").click();
  await page.getByText("Capitals", { exact: true }).click();
  await courses.start("er");
  const loads = countLoads(page);

  await release(page);

  await expect.poll(loads).toBe(1);
  await expect(page.getByText("Lesson: er")).toBeVisible();
  await expect(typing.timePassed).toHaveText("0");
  await openPlace(page, "Courses");
  await expect(courses.course("Combinations")).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("switch", { name: "Capitals" })).toBeChecked();
  await openPlace(page, "Statistics");
  await expect(page.getByRole("radio", { name: "Year" })).toBeChecked();
});

test("Test under way", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const loads = countLoads(page);
  let typed = await typing.typeRight(3);

  await release(page);
  await hearStatus(page);
  typed += await typing.typeRight(3);
  await page.keyboard.press("Escape");

  await expect(typing.figure("Accuracy")).toContainText("100");
  const presses = (await trainer.journal()).filter(({ kind, typed: key }) => kind === "press" && key !== "Escape");
  expect(presses.map(({ typed: key }) => key).join("")).toBe(typed);
  expect(loads()).toBe(0);
  await openPlace(page, "Test");
  await expect.poll(loads).toBe(1);
});

test("Same version again", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await page.waitForResponse("**/api/status");
  const text = await typing.letters();
  const loads = countLoads(page);
  await trainer.stop();
  await expect(typing.silent).toBeVisible();

  await trainer.start();

  await expect(typing.silent).toHaveCount(0);
  await hearStatus(page);
  expect(loads()).toBe(0);
  expect(await typing.letters()).toBe(text);
});
