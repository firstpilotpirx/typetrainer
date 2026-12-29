import type { Locator, Page } from "@playwright/test";

/** Every line but the last holds at least this many letters. */
const FIRST_LINE = 30;

/** What the user sees and does on the page. */
export class TypingPage {
  readonly text: Locator;
  readonly secondsLeft: Locator;
  readonly silent: Locator;

  constructor(private readonly page: Page) {
    this.text = page.getByRole("group", { name: "Text to type" });
    this.secondsLeft = page.getByRole("timer", { name: "Seconds left" });
    this.silent = page.getByRole("alert").filter({ hasText: "does not answer" });
  }

  /** Opens the page and waits for its first test. */
  async open(): Promise<void> {
    await this.page.goto("/");
    await this.text.waitFor();
  }

  /** Opens the page and types some letters of its first test, which it returns. */
  async begin(count: number): Promise<string> {
    await this.open();
    const first = await this.letters();
    await this.typeRight(count);
    return first;
  }

  /** The letters on the screen. */
  async letters(): Promise<string> {
    return (await this.text.textContent()) ?? "";
  }

  /** The looks of the first letters on the screen. */
  async looks(count: number): Promise<(string | null)[]> {
    const letters = await this.text.locator("[data-look]").all();
    return Promise.all(letters.slice(0, count).map((letter) => letter.getAttribute("data-look")));
  }

  /** Types the next letters of the text without a mistake; the cursor stands in the first line. */
  async typeRight(count: number): Promise<string> {
    const cursor = (await this.looks(FIRST_LINE)).indexOf("current");
    if (cursor === -1) throw new Error("the cursor left the first line");
    const typed = (await this.letters()).slice(cursor, cursor + count);
    await this.page.keyboard.type(typed);
    return typed;
  }

  async type(letters: string): Promise<void> {
    await this.page.keyboard.type(letters);
  }

  /** Types letters, then a wrong one, removes it and types on. */
  async typeWithBackspace(before: string, wrong: string, after: string): Promise<void> {
    await this.type(before + wrong);
    await this.page.keyboard.press("Backspace");
    await this.type(after);
  }

  figure(name: "Speed" | "Accuracy" | "Consistency"): Locator {
    return this.page.getByRole("group", { name });
  }
}
