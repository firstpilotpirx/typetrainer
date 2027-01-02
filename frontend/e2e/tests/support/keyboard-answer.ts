import type { Page } from "@playwright/test";

/** The keyboard of the design pictures. */
const PICTURED = { keyboard: "dactyl_3x5", layout: "colemak" };
/** The keyboards a page of an older version knows; every other one stands in a field of its own. */
const OLDER: ReadonlySet<string> = new Set(["standard", "dactyl_3x5", "dactyl_3x6", "dactyl_4x6"]);

/** Makes the trainer answer that this keyboard was chosen before and whether it is shown below the text. */
export async function answerWithKeyboard(page: Page, chosen = PICTURED, isShown = false): Promise<void> {
  const { keyboard, layout } = chosen;
  const named = OLDER.has(keyboard) ? { keyboard } : { keyboard: "standard", keyboard_shape: keyboard };
  const others = { enter_at_line_end: false, keyboard_in_lessons: isShown, keyboard_in_tests: isShown };
  await page.route("**/api/page-settings", (route) => route.fulfill({ json: { ...others, ...named, layout } }));
}
