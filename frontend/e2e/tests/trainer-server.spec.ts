import { expect, test, TypingPage } from "./support";

test("Page opened", async ({ page }) => {
  const complaints: string[] = [];
  page.on("console", (message) => complaints.push(message.text()));
  page.on("pageerror", (error) => complaints.push(error.message));
  const typing = new TypingPage(page);

  await page.goto("/");

  await expect(page).toHaveTitle("typetrainer");
  await expect(typing.secondsLeft).toHaveText("60");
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
