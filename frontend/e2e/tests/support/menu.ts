import type { Page } from "@playwright/test";

/** A place of the menu. */
export type Place = "Test" | "Courses" | "Repeat" | "Statistics";

/** Opens a place from the menu. */
export async function openPlace(page: Page, name: Place): Promise<void> {
  await page.getByRole("navigation", { name: "Places" }).getByRole("button", { name, exact: true }).click();
}
