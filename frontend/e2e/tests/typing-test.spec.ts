import { expect, test, TypingPage } from "./support";

test.describe("Typing screen", () => {
  test.use({ words: ["their"] });

  test("Right and wrong letters", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();

    await page.keyboard.type("thri");

    expect(await typing.looks(6)).toEqual(["right", "right", "wrong", "right", "current", "coming"]);
    expect((await typing.letters()).slice(0, 6)).toBe("their ");
  });

  test("Corrected letter", async ({ page, trainer }) => {
    const typing = new TypingPage(page);
    await typing.open();
    await page.keyboard.type("tx");

    await page.keyboard.press("Backspace");
    await page.keyboard.type("h");

    expect(await typing.looks(3)).toEqual(["right", "corrected", "current"]);
    await page.keyboard.press("Escape");
    await expect(typing.figure("Accuracy")).toContainText("67");
    const presses = (await trainer.journal()).filter(({ kind }) => kind === "press");
    expect(presses.map(({ typed, position, correction }) => [typed, position, correction])).toEqual([
      ["t", 0, false],
      ["x", 1, false],
      ["Backspace", 1, false],
      ["h", 1, true],
    ]);
  });
});

test("Clock waits for the first letter", async ({ page }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();

  await page.clock.fastForward(30_000);

  await expect(typing.secondsLeft).toHaveText("60");
});

test("Time is over", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(5);
  await page.clock.fastForward(50_000);
  await expect(typing.secondsLeft).toHaveText(/^\d$/);
  await expect(typing.text).toBeVisible();

  await page.clock.fastForward(10_000);

  await expect(typing.figure("Speed")).toContainText("1");
  await expect(typing.figure("Accuracy")).toContainText("100");
  await expect(typing.text).toHaveCount(0);
  expect((await trainer.journal()).at(-1)).toMatchObject({ type: "test_finished", ended: "time", elapsed_ms: 60_000 });
});

test("Longer test", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();

  await page.getByText("120 s").click();

  await expect(typing.secondsLeft).toHaveText("120");
  await typing.typeRight(3);
  await page.clock.fastForward(70_000);
  await expect(typing.secondsLeft).toHaveText(/^(4\d|50)$/);
  await page.clock.fastForward(50_000);
  await expect(typing.figure("Speed")).toBeVisible();
  const journal = await trainer.journal();
  expect(journal.at(0)).toMatchObject({ type: "test_started", seconds: 120 });
  expect(String(journal.at(0)?.["started_at"])).toMatch(/\+0[12]:00$/);
  expect(journal.at(-1)).toMatchObject({ type: "test_finished", elapsed_ms: 120_000 });
});

test("New text", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const first = await typing.letters();
  await typing.typeRight(3);

  await page.keyboard.press("Tab");

  await expect.poll(() => typing.letters()).not.toBe(first);
  await expect(typing.secondsLeft).toHaveText("60");
  expect(await typing.looks(2)).toEqual(["current", "coming"]);
});

test("New text after the results", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const first = await typing.letters();
  await typing.typeRight(3);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();

  await page.keyboard.press("Tab");

  await expect(typing.text).toBeVisible();
  expect(await typing.letters()).not.toBe(first);
  await expect(typing.secondsLeft).toHaveText("60");
});

test("Early finish", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(10);
  await page.clock.fastForward(12_000);

  await page.keyboard.press("Escape");

  // 10 letters are 2 words; in 12 seconds that is 10 words per minute, a little less for the time of typing.
  await expect(typing.figure("Speed")).toContainText(/^Speed(8|9|10)/);
  const ending = (await trainer.journal()).at(-1);
  expect(ending).toMatchObject({ type: "test_finished", ended: "stopped" });
  expect(Number(ending?.["elapsed_ms"])).toBeGreaterThanOrEqual(12_000);
  expect(Number(ending?.["elapsed_ms"])).toBeLessThan(16_000);
});

test("Escape before typing", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const text = await typing.letters();

  await page.keyboard.press("Escape");

  await typing.typeRight(1);
  expect(await typing.letters()).toBe(text);
  await expect
    .poll(async () => (await trainer.journal()).map(({ type }) => type))
    .toEqual(["test_started", "key", "key"]);
});
