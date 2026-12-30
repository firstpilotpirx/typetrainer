import { ENTER, expect, test, TypingPage } from "./support";

test("Recorded Enter", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.turnEnterOn();

  const line = await typing.typeFirstLine();

  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();
  const presses = (await trainer.journal()).filter(({ kind }) => kind === "press");
  const words = line.split(" ");
  expect(presses).toHaveLength(line.length + 1);
  expect(presses.at(-1)).toMatchObject({
    expected: ENTER,
    typed: ENTER,
    word: words.length - 1,
    position: words.at(-1)?.length,
  });
});

test("Keys outside a test", async ({ page, trainer }) => {
  await page.clock.install();
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(4);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();
  const before = await trainer.journal();

  await page.keyboard.type("letters");

  await page.clock.fastForward(5000);
  await page.keyboard.press("Tab");
  await expect(typing.text).toBeVisible();
  expect(await trainer.journal()).toEqual(before);
});

test("Page closed during a test", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  const typed = await typing.typeRight(6);

  await page.close();

  await expect
    .poll(async () =>
      (await trainer.journal())
        .filter(({ kind }) => kind === "press")
        .map(({ typed }) => typed)
        .join(""),
    )
    .toBe(typed);
  expect((await trainer.journal()).filter(({ type }) => type === "test_finished")).toEqual([]);
});

test("Keys that are no letters are recorded and do not move the cursor", async ({ page, trainer }) => {
  const typing = new TypingPage(page);
  await typing.open();
  await typing.typeRight(1);

  await page.keyboard.press("Shift");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Control+KeyX");

  expect(await typing.looks(2)).toEqual(["right", "current"]);
  await page.keyboard.press("Escape");
  await expect(typing.figure("Speed")).toBeVisible();
  const presses = (await trainer.journal()).filter(({ kind }) => kind === "press").slice(1);
  expect(presses.map(({ typed, position }) => [typed, position])).toEqual([
    ["Shift", 1],
    ["Other", 1],
    ["Control", 1],
    ["Other", 1],
  ]);
});
