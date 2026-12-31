import { expect, type Locator, type Page } from "@playwright/test";
import { PracticePage } from "./practice-page";
import { TypingPage } from "./typing-page";

/** Practice of the user's mistakes by steps. */
export class StepsPage {
  readonly mode: Locator;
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
  private readonly practice: PracticePage;
  private readonly typing: TypingPage;

  constructor(private readonly page: Page) {
    this.practice = new PracticePage(page);
    this.typing = new TypingPage(page);
    this.mode = page.getByRole("radiogroup", { name: "Practice", exact: true });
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

  /** Opens the page and the choice of mistakes. */
  async open(): Promise<void> {
    await this.practice.open();
    await this.practice.choose("My mistakes");
    await expect(this.practice.startButton).toBeEnabled();
  }

  /** Starts practice of the mistakes of a kind. */
  async start(kind: string): Promise<void> {
    await this.practice.choose(kind);
    await this.practice.start();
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
