// The pictures are the agreed ones of the whole page. Their hint is a little larger and their text stands nearer to the
// time than in the older agreed pictures, which hold, so only the parts with Enter are compared.
// They are drawn with the system fonts of macOS, so these tests hold on macOS only.
import type { Locator, Page, TestInfo } from "@playwright/test";
import { expect, test, TypingPage } from "../support";
import { type Area, expectDesignPart, type Rows } from "../support/expect-design";
import { answerWithEnter } from "../support/mock-answers";

const PAGE = { width: 1280, height: 720 };
/** The pictures have two pixels for one of the page. */
const PICTURE_DENSITY = 2;
/** Where the three lines and the switch stand in the pictures, in CSS pixels. */
const LINES_IN_PICTURE = { top: 184, height: 189 };
const SWITCH_IN_PICTURE = { top: 437, height: 20 };
/**
 * Where the cursor or the sign stands after the 42 letters of the first line. The comparison reads a line as text and
 * takes the sign after it for another letter each time, so both sides of this place are compared on their own.
 */
const LETTERS_END = 1037;
/** The empty rows compared above and below a part. */
const EDGE = 10;
const SWITCH_UNDER_HINT = 20;

test.use({ viewport: PAGE });

async function boxOf(part: Locator): Promise<Area> {
  const box = await part.boundingBox();
  if (box === null) throw new Error("a part of the screen is not on the page");
  return box;
}

const middleOf = ({ x, width }: Area): number => x + width / 2;

/** Opens the page with the text and the choice of the pictures; `line` is the first line of the text. */
async function openWithEnter(page: Page): Promise<{ readonly typing: TypingPage; readonly line: string }> {
  const [line = ""] = await answerWithEnter(page);
  const typing = new TypingPage(page);
  await typing.open();
  await expect(typing.enterSwitch).toBeChecked();
  return { typing, line };
}

/**
 * A part of the page looks like the rows of the picture where that part stands: over the whole width, cut into columns
 * at the given places.
 */
async function expectPart(
  part: Locator,
  info: TestInfo,
  picture: string,
  { top, height, cuts = [] }: Rows & { readonly cuts?: readonly number[] },
): Promise<void> {
  const { y } = await boxOf(part);
  const rows = height + 2 * EDGE;
  const ends = [...cuts, PAGE.width];
  for (const [at, end] of ends.entries()) {
    const x = at === 0 ? 0 : (ends[at - 1] ?? 0);
    const design = {
      x: x * PICTURE_DENSITY,
      y: (top - EDGE) * PICTURE_DENSITY,
      width: (end - x) * PICTURE_DENSITY,
      height: rows * PICTURE_DENSITY,
    };
    const clip = { x, y: y - EDGE, width: end - x, height: rows };
    await expectDesignPart(part.page(), info, { picture, part: design }, clip);
  }
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`Enter at the end of a line, ${theme}`, () => {
    test.use({ colorScheme: theme, deviceScaleFactor: 3 });

    const before = `typing-screen/enter-before-${theme}.design.png`;
    const typed = `typing-screen/enter-typing-${theme}.design.png`;

    test("the text looks as agreed before typing", async ({ page }, info) => {
      const { typing } = await openWithEnter(page);
      await expectPart(typing.text, info, before, { ...LINES_IN_PICTURE, cuts: [LETTERS_END] });
    });

    test("the switch looks as agreed", async ({ page }, info) => {
      const { typing } = await openWithEnter(page);
      await expectPart(typing.enterLabel, info, before, SWITCH_IN_PICTURE);
    });

    test("the text looks as agreed while typing", async ({ page }, info) => {
      const { typing, line } = await openWithEnter(page);
      await typing.type(line);
      await expectPart(typing.text, info, typed, { ...LINES_IN_PICTURE, cuts: [LETTERS_END] });
    });
  });
}

test("the switch stands under the hint, and nothing moves when it goes", async ({ page }) => {
  const { typing } = await openWithEnter(page);
  const text = await boxOf(typing.text);
  const hint = await boxOf(typing.hint);
  const label = await boxOf(typing.enterLabel);

  await typing.type("t");
  await expect(typing.enterSwitch).toHaveCount(0);

  expect(label.y - (hint.y + hint.height)).toBeCloseTo(SWITCH_UNDER_HINT, 1);
  expect(middleOf(label)).toBeCloseTo(middleOf(hint), 0);
  expect(await boxOf(typing.text)).toEqual(text);
  expect((await boxOf(typing.hint)).y).toBe(hint.y);
});
