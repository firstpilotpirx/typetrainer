import { execFile } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";
import { expect, type Page, type TestInfo } from "@playwright/test";

const run = promisify(execFile);
const DESIGNS = path.join(import.meta.dirname, "../design");
/** Where a page of its own shows a picture that is cut; nothing is asked from the network. */
const PICTURE_URL = "http://picture.localhost/";

/** What `kit design-diff` found; it is no part of this repository and must be on the PATH. */
async function differences(design: string, shot: string, report: string): Promise<string> {
  try {
    await run("kit", ["design-diff", "design", design, shot, "--report", report]);
    return "";
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      throw new Error("the design tests need the program `kit` of agent-kit on the PATH", { cause: error });
    }
    if (error instanceof Error && "stdout" in error && "stderr" in error) {
      return `${String(error.stdout)}${String(error.stderr)}`;
    }
    throw error;
  }
}

/** A part of the page, in CSS pixels. */
export type Area = Readonly<Record<"x" | "y" | "width" | "height", number>>;

/** The part of the page at that place looks like the picture within 2 pixels. */
export async function expectDesign(page: Page, info: TestInfo, picture: string, clip: Area): Promise<void> {
  const shot = info.outputPath("program.png");
  await page.screenshot({ path: shot, clip, animations: "disabled" });
  await expectShot(shot, info, picture);
}

/** Some rows of the page, in pixels of the screen. */
export type Rows = Readonly<Record<"top" | "height", number>>;

/**
 * As `expectDesign`, for a picture whose height is no whole number of CSS pixels: a screenshot has whole ones only, and
 * the comparison would stretch it and blur its lines.
 */
export async function expectDesignRows(page: Page, info: TestInfo, picture: string, rows: Rows): Promise<void> {
  const shot = info.outputPath("program.png");
  const whole = info.outputPath("whole.png");
  await page.screenshot({ path: whole, animations: "disabled" });
  await savePart(page, whole, { y: rows.top, height: rows.height }, shot);
  await expectShot(shot, info, picture);
}

/** As `expectDesignRows`, for some rows of a picture that shows more. */
export async function expectDesignRowsPart(
  page: Page,
  info: TestInfo,
  { picture, part }: { readonly picture: string; readonly part: Rows },
  rows: Rows,
): Promise<void> {
  const design = info.outputPath("design.png");
  await savePart(page, path.join(DESIGNS, picture), { y: part.top, height: part.height }, design);
  await expectDesignRows(page, info, design, rows);
}

/** As `expectDesign`, for a part of a picture of the whole page; `part` is in pixels of the picture. */
export async function expectDesignPart(
  page: Page,
  info: TestInfo,
  { picture, part }: { readonly picture: string; readonly part: Area },
  clip: Area,
): Promise<void> {
  const design = info.outputPath("design.png");
  await savePart(page, path.join(DESIGNS, picture), part, design);
  await expectDesign(page, info, design, clip);
}

/** A part of a picture; without `x` and `width` it has whole rows. */
type Part = Pick<Area, "y" | "height"> & Partial<Area>;

/** Saves a part of a picture as a picture of its own. */
async function savePart(page: Page, whole: string, part: Part, file: string): Promise<void> {
  // The program lets its own page show no picture from outside.
  const blank = await page.context().newPage();
  await blank.route(PICTURE_URL, (route) => route.fulfill({ path: whole }));
  await blank.goto(PICTURE_URL);
  const saving = blank.waitForEvent("download");
  await blank.evaluate(cutPart, { url: PICTURE_URL, ...part });
  await (await saving).saveAs(file);
  await blank.close();
}

/** Runs in the browser: saves a part of a picture as a picture of its own. */
async function cutPart({ url, x = 0, y, width, height }: Part & { readonly url: string }): Promise<void> {
  const image = new Image();
  image.src = url;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = width ?? image.width;
  canvas.height = height;
  canvas.getContext("2d")?.drawImage(image, -x, -y);
  const link = document.createElement("a");
  link.href = canvas.toDataURL("image/png");
  link.download = "part.png";
  link.click();
}

async function expectShot(shot: string, info: TestInfo, picture: string): Promise<void> {
  const report = info.outputPath("report");
  expect(await differences(path.resolve(DESIGNS, picture), shot, report)).toBe("");
}
