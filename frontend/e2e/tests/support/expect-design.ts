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
  const report = info.outputPath("report");
  await page.screenshot({ path: shot, clip, animations: "disabled" });
  expect(await differences(path.join(DESIGNS, picture), shot, report)).toBe("");
}
