import { ENTER, expect, test, TypingPage } from "./support";

test("Enter moves to the next line", async ({ page }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const words = await typing.letters();
  await typing.turnEnterOn();
  expect((await typing.letters()).replaceAll(ENTER, " ")).toBe(words);

  const line = await typing.typeFirstLine();

  expect((await typing.looks(line.length + 2)).slice(-2)).toEqual(["right", "current"]);
  await expect(typing.enterSwitch).toHaveCount(0);
});

test("Kept after a restart", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.turnEnterOn();

  await trainer.stop();
  await trainer.start();
  await page.reload();

  await expect(typing.enterSwitch).toBeChecked();
  await expect(typing.text).toContainText(ENTER);
});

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

test.describe("Wrong letters in sight", () => {
  test.use({ words: ["their"] });

  test("Wrong letter below the expected one", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();
    const text = await typing.letters();
    const box = await typing.text.boundingBox();
    const ends = await typing.letterEnds(text.length);

    await typing.type("thri");

    expect(await typing.lettersBelow(6)).toEqual(["", "", "r", "", "", ""]);
    expect(await typing.letters()).toBe(text);
    expect(await typing.text.boundingBox()).toEqual(box);
    expect(await typing.letterEnds(text.length)).toEqual(ends);
  });

  test("Removed mistake", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();
    await typing.type("thx");
    expect(await typing.lettersBelow(4)).toEqual(["", "", "x", ""]);

    await page.keyboard.press("Backspace");

    expect(await typing.lettersBelow(4)).toEqual(["", "", "", ""]);
  });
});

test.describe("Place to type in sight", () => {
  test.use({ words: ["their"] });

  test("Next letter on the block", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();
    expect(await typing.placesOnBlocks(6)).toEqual([0]);
    const ends = await typing.letterEnds(6);

    await typing.type("th");

    expect(await typing.placesOnBlocks(6)).toEqual([2]);
    expect(await typing.letterEnds(6)).toEqual(ends);
  });

  test("Next place is a space", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();

    await typing.type("their");

    expect((await typing.letters()).charAt(5)).toBe(" ");
    expect(await typing.placesOnBlocks(7)).toEqual([5]);
  });

  test("Block after a wrong letter", async ({ page }) => {
    const typing = new TypingPage(page);
    await typing.open();

    await typing.type("thx");

    expect(await typing.placesOnBlocks(6)).toEqual([2, 3]);
  });
});

test("Clock waits for the first letter", async ({ page }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();

  await page.clock.fastForward(30_000);

  await expect(typing.timeLeft).toHaveText("1:00");
});

test("Time is over", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(5);
  await page.clock.fastForward(50_000);
  await expect(typing.timeLeft).toHaveText(/^\d$/);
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

  await page.getByText("5 min").click();

  await expect(typing.timeLeft).toHaveText("5:00");
  await typing.typeRight(3);
  await page.clock.fastForward(250_000);
  await expect(typing.timeLeft).toHaveText(/^(4\d|50)$/);
  await expect(typing.text).toBeVisible();
  await page.clock.fastForward(50_000);
  await expect(typing.figure("Speed")).toBeVisible();
  const journal = await trainer.journal();
  expect(journal.at(0)).toMatchObject({ type: "test_started", seconds: 300 });
  expect(String(journal.at(0)?.["started_at"])).toMatch(/\+0[12]:00$/);
  expect(journal.at(-1)).toMatchObject({ type: "test_finished", elapsed_ms: 300_000 });
  const chart = page.getByRole("img", { name: /Speed during the test/ });
  const drawing = await chart.boundingBox();
  const lastLabel = await chart.getByText("300 s", { exact: true }).boundingBox();
  const rightOf = (box: typeof drawing) => (box?.x ?? Number.NaN) + (box?.width ?? Number.NaN);
  expect(rightOf(lastLabel)).toBeLessThanOrEqual(rightOf(drawing));
});

test("Own length", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();

  await typing.enterLength(90);

  await expect(typing.timeLeft).toHaveText("1:30");
  await expect(page.getByRole("radio", { name: "1:30" })).toBeChecked();
  await typing.typeRight(3);
  await page.clock.fastForward(90_000);
  await expect(typing.figure("Speed")).toBeVisible();
  const journal = await trainer.journal();
  expect(journal.at(0)).toMatchObject({ type: "test_started", seconds: 90 });
  expect(journal.at(-1)).toMatchObject({ type: "test_finished", ended: "time", elapsed_ms: 90_000 });
});

test("Time left in a long test", async ({ page }) => {
  await page.clock.install({ time: new Date("2026-01-31T09:30:00Z") });
  const typing = new TypingPage(page);
  await typing.open();
  await typing.enterLength(90);
  await expect(typing.timeLeft).toHaveText("1:30");
  await page.clock.pauseAt(new Date("2026-01-31T10:30:00Z"));
  await typing.typeRight(1);

  await page.clock.fastForward(20_000);

  await expect(typing.timeLeft).toHaveText("1:10");
});

for (const end of ["Enter", "Escape"]) {
  test(`Entering a length is not typing, ended with ${end}`, async ({ page, trainer }) => {
    await page.clock.install();
    const typing = new TypingPage(page);
    await typing.open();
    const field = await typing.openLengthField();

    await page.keyboard.type("letters 45");
    await expect(field).toHaveValue("letters 45");
    await page.keyboard.press("ControlOrMeta+a");
    await page.keyboard.type("45");
    await page.keyboard.press(end);

    await expect(field).toHaveCount(0);
    const full = end === "Enter" ? "45" : "1:00";
    await expect(typing.timeLeft).toHaveText(full);
    await page.clock.fastForward(5000);
    await expect(typing.timeLeft).toHaveText(full);
    expect(await trainer.journal()).toEqual([]);
  });
}

test("New text", async ({ page }) => {
  const typing = new TypingPage(page);
  const first = await typing.begin(3);

  await page.keyboard.press("Tab");

  await expect.poll(() => typing.letters()).not.toBe(first);
  await expect(typing.timeLeft).toHaveText("1:00");
  expect(await typing.looks(2)).toEqual(["current", "coming"]);
});

test("New text after the results", async ({ page }) => {
  const typing = new TypingPage(page);
  const first = await typing.begin(3);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();

  await page.keyboard.press("Tab");

  await expect(typing.text).toBeVisible();
  expect(await typing.letters()).not.toBe(first);
  await expect(typing.timeLeft).toHaveText("1:00");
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
