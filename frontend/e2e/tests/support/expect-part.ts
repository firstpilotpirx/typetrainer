import type { Locator, TestInfo } from "@playwright/test";
import { type Area, expectDesignPart } from "./expect-design";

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
