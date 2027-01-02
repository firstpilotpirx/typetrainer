import type { Locator, TestInfo } from "@playwright/test";
import { type Area, expectDesignPart } from "./expect-design";
import { StepsPage } from "./steps-page";
import { TypingPage } from "./typing-page";

/** The pictures of whole pages have three pixels for one of the page. */
export const PICTURE_DENSITY = 3;

export async function boxOf(part: Locator): Promise<Area> {
  const box = await part.boundingBox();
  if (box === null) throw new Error("a part of the screen is not on the page");
  return box;
}

/**
 * A part of the page looks like the same part of the picture, whose place on the page is another one; `pictured` is in
 * CSS pixels.
 */
export async function expectPart(part: Locator, info: TestInfo, picture: string, pictured: Area): Promise<void> {
  const box = await boxOf(part);
  const x = Math.floor(pictured.x);
  const y = Math.floor(pictured.y);
  const size = { width: Math.ceil(pictured.width) + 1, height: Math.ceil(pictured.height) + 1 };
  const design = {
    x: x * PICTURE_DENSITY,
    y: y * PICTURE_DENSITY,
    width: size.width * PICTURE_DENSITY,
    height: size.height * PICTURE_DENSITY,
  };
  const clip = { x: box.x - (pictured.x - x), y: box.y - (pictured.y - y), ...size };
  await expectDesignPart(part.page(), info, { picture, part: design }, clip);
}

/** Each part of the typing screen of practice by steps looks like its part of the picture. */
export async function expectStepsTyped(
  time: Locator,
  info: TestInfo,
  picture: string,
  pictured: Readonly<Record<"time" | "steps" | "text" | "hint", Area>>,
): Promise<void> {
  const steps = new StepsPage(time.page());
  await expectPart(time, info, picture, pictured.time);
  await expectPart(steps.header, info, picture, pictured.steps);
  await expectPart(new TypingPage(time.page()).text, info, picture, pictured.text);
  await expectPart(steps.lastLine, info, picture, pictured.hint);
}
