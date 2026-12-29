import { execFile } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";
import { expect, type Page, type TestInfo } from "@playwright/test";

const run = promisify(execFile);
const DESIGNS = path.join(import.meta.dirname, "../design");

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
  const whole = await page.screenshot({ animations: "disabled" });
  // The program lets its own page show no picture from outside.
  const blank = await page.context().newPage();
  const saving = blank.waitForEvent("download");
  await blank.evaluate(cutRows, { url: `data:image/png;base64,${whole.toString("base64")}`, ...rows });
  await (await saving).saveAs(shot);
  await blank.close();
  await expectShot(shot, info, picture);
}

/** Runs in the browser: saves the rows of a picture as a picture of their own. */
async function cutRows({ url, top, height }: Rows & { readonly url: string }): Promise<void> {
  const image = new Image();
  image.src = url;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = image.width;
  canvas.height = height;
  canvas.getContext("2d")?.drawImage(image, 0, -top);
  const link = document.createElement("a");
  link.href = canvas.toDataURL("image/png");
  link.download = "rows.png";
  link.click();
}

async function expectShot(shot: string, info: TestInfo, picture: string): Promise<void> {
  const report = info.outputPath("report");
  expect(await differences(path.join(DESIGNS, picture), shot, report)).toBe("");
}
