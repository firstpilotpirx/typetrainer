import { expect, type Page } from "@playwright/test";
import { answerAsInTheDesign } from "./mock-answers";
import { TypingPage } from "./typing-page";

const START = new Date("2026-01-31T09:30:00Z");

/** Types as the picture shows: 3 corrected letters, 2 wrong ones, a space the first of them, the cursor in "three". */
async function typeAsInTheDesign(typing: TypingPage): Promise<void> {
  await typing.typeWithBackspace("their ho", "x", "use");
  await typing.typeWithBackspace(" wo", "x", "uld");
  await typing.typeWithBackspace(" nev r c", "x", "hange");
  await typing.type(" aftwr ");
  await typing.type("three".slice(0, -1));
}

/** Opens the page and types until 38 seconds are left. */
export async function openAsInTheDesign(page: Page, hasWeakSpots?: boolean): Promise<void> {
  await answerAsInTheDesign(page, hasWeakSpots);
  await page.clock.install({ time: START });
  const typing = new TypingPage(page);
  await typing.open();
  await page.clock.pauseAt(new Date(START.getTime() + 60_000));
  await typeAsInTheDesign(typing);
  await page.clock.fastForward(22_000);
  await expect(typing.timeLeft).toHaveText("38");
}
