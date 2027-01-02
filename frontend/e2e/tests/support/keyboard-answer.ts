import type { Page } from "@playwright/test";

/** The keyboard of the design pictures. */
const PICTURED = { keyboard: "dactyl_3x5", layout: "colemak" };

/** Makes the trainer answer that this keyboard was chosen before. */
export async function answerWithKeyboard(page: Page, chosen = PICTURED): Promise<void> {
  const others = { enter_at_line_end: false, keyboard_in_lessons: false, keyboard_in_tests: false };
  await page.route("**/api/page-settings", (route) => route.fulfill({ json: { ...others, ...chosen } }));
}
