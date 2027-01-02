import { expect, type Locator, type Page } from "@playwright/test";
import { PlacePage } from "./place-page";

/** Practice of the user's mistakes by steps, and the lines of a lesson. */
export class StepsPage extends PlacePage {
  /** Which kinds of mistakes can be trained. */
  readonly kinds: Locator;
  /** The mistake of the present line and its steps. */
  readonly header: Locator;
  /** The four steps of the mistake of the present line. */
  readonly steps: Locator;
  readonly currentStep: Locator;
  readonly lastLine: Locator;
  /** What each mistake reached, in the results. */
  readonly trained: Locator;
  readonly startButton: Locator;

  constructor(page: Page) {
    super(page, "Repeat");
    this.startButton = page.getByRole("button", { name: "Start", exact: true });
    this.kinds = page.getByRole("radiogroup", { name: "Which mistakes" });
    this.header = page.getByRole("list", { name: "Steps" }).locator("..");
    this.steps = page.getByRole("list", { name: "Steps" }).getByRole("listitem");
    this.currentStep = page.locator('[aria-current="step"]');
    this.lastLine = page.getByText(/^Last line \d+ %/);
    this.trained = page.getByRole("list", { name: "Trained mistakes" }).getByRole("listitem");
  }

  /** The mistakes of a kind the trainer picked. */
  mistakes(kind: "Letters" | "Combinations" | "Words"): Locator {
    return this.page.getByRole("list", { name: kind, exact: true }).getByRole("listitem");
  }

  protected async waitForChoice(): Promise<void> {
    await expect(this.startButton).toBeEnabled();
  }

  /** Starts practice of the mistakes of a kind. */
  async start(kind: string): Promise<void> {
    await this.kinds.getByText(kind, { exact: true }).click();
    await this.startButton.click();
    await this.typing.text.waitFor();
  }

  /** The line the cursor stands in, with its end. */
  async line(): Promise<string> {
    const lines = this.typing.text.locator("> div");
    return (await lines.filter({ has: this.page.locator('[data-look="current"]') }).textContent()) ?? "";
  }

  /** Types the line from its beginning, with some wrong first letter that is corrected at once, and waits for the added one. */
  async typeLine(wrongFirst = ""): Promise<string> {
    const line = await this.line();
    const added = this.page.waitForResponse("**/lines");
    if (wrongFirst === "") await this.typing.type(line);
    else await this.typing.typeWithBackspace("", wrongFirst, line);
    expect((await added).ok()).toBe(true);
    return line;
  }

  /** Types that many lines without a mistake. */
  async typeLines(count: number): Promise<void> {
    for (let typed = 0; typed < count; typed += 1) await this.typeLine();
  }
}
