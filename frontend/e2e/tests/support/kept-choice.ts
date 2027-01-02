import type { Page } from "@playwright/test";

/** Makes a choice and waits until the trainer kept it. */
export async function untilKept(page: Page, choose: () => Promise<unknown>): Promise<void> {
  const answer = page.waitForResponse((response) => response.request().method() === "PUT");
  await choose();
  if (!(await answer).ok()) throw new Error("the trainer did not keep the choice");
}
