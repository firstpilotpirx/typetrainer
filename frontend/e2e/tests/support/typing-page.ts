import { expect, type Locator, type Page } from "@playwright/test";

/** Every line but the last holds at least this many letters. */
const FIRST_LINE = 30;
const ENTER_SWITCH = "Enter at the end of a line";
/** How the text shows Enter. */
export const ENTER = "↵";

/** What the user sees and does on the page. */
export class TypingPage {
  readonly text: Locator;
  readonly timeLeft: Locator;
  /** The time of a lesson. */
  readonly timePassed: Locator;
  readonly lengths: Locator;
  readonly silent: Locator;
  /** Whether a line ends with Enter. */
  readonly enterSwitch: Locator;

  /** The switch as the user sees it, with its name. */
  readonly enterLabel: Locator;
  /** Which keys do what, under the text. */
  readonly hint: Locator;

  constructor(private readonly page: Page) {
    this.enterSwitch = page.getByRole("switch", { name: ENTER_SWITCH });
    this.enterLabel = page.locator("label").filter({ hasText: ENTER_SWITCH });
    this.hint = page.getByRole("paragraph").filter({ hasText: "new text" });
    this.text = page.getByRole("group", { name: "Text to type" });
    this.timeLeft = page.getByRole("timer", { name: "Time left" });
    this.timePassed = page.getByRole("timer", { name: "Time passed" });
    this.lengths = page.getByRole("radiogroup", { name: "Length of the test" });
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

  /** Opens the field for a length of the user's own; `name` is what the button of that length shows. */
  async openLengthField(name = "Custom"): Promise<Locator> {
    await this.lengths.getByText(name, { exact: true }).click();
    const field = this.page.getByRole("textbox", { name: "Seconds" });
    await expect(field).toBeFocused();
    return field;
  }

  /** Takes an own length in the field of Custom. */
  async enterLength(seconds: number): Promise<void> {
    await this.openLengthField();
    await this.page.keyboard.type(String(seconds));
    await this.page.keyboard.press("Enter");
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

  /** What the page draws below each of the first letters; nothing is an empty text. */
  async lettersBelow(count: number): Promise<string[]> {
    const letters = await this.text.locator("[data-look]").all();
    const drawn = letters.slice(0, count).map((letter) =>
      letter.evaluate((element) => {
        const { content } = getComputedStyle(element, "::after");
        return content === "none" ? "" : content.replaceAll('"', "");
      }),
    );
    return Promise.all(drawn);
  }

  /** Where each of the first letters ends, and its height on the page. */
  async letterEnds(count: number): Promise<{ readonly right: number; readonly top: number }[]> {
    const letters = await this.text.locator("[data-look]").all();
    const ends = letters.slice(0, count).map((letter) =>
      letter.evaluate((element) => {
        const { right, top } = element.getBoundingClientRect();
        return { right, top };
      }),
    );
    return Promise.all(ends);
  }

  /** The places of the first letters that stand on a background of their own: the one to type and the wrong ones. */
  async placesOnBlocks(count: number): Promise<number[]> {
    const letters = await this.text.locator("[data-look]").all();
    const filled = await Promise.all(
      letters
        .slice(0, count)
        .map((letter) =>
          letter.evaluate((element) => getComputedStyle(element).backgroundColor !== "rgba(0, 0, 0, 0)"),
        ),
    );
    return filled.flatMap((isFilled, place) => (isFilled ? [place] : []));
  }

  /** Types the next letters of the text without a mistake; the cursor stands in the first line. */
  async typeRight(count: number): Promise<string> {
    const cursor = (await this.looks(FIRST_LINE)).indexOf("current");
    if (cursor === -1) throw new Error("the cursor left the first line");
    const typed = (await this.letters()).slice(cursor, cursor + count);
    await this.page.keyboard.type(typed);
    return typed;
  }

  /** Turns Enter at the end of a line on and waits until the trainer kept it. */
  async turnEnterOn(): Promise<void> {
    const kept = this.page.waitForResponse((answer) => answer.request().method() === "PUT");
    await this.page.getByText(ENTER_SWITCH, { exact: true }).click();
    await expect(this.enterSwitch).toBeChecked();
    expect((await kept).ok()).toBe(true);
  }

  /** Types the first line of a text with Enter, and Enter; returns the letters before it. */
  async typeFirstLine(): Promise<string> {
    const [line = ""] = (await this.letters()).split(ENTER);
    await this.type(line);
    await this.page.keyboard.press("Enter");
    return line;
  }

  async type(letters: string): Promise<void> {
    await this.page.keyboard.type(letters);
  }

  /** Types as many of the first letters of a new text, changed by `mistype`, ends the test and waits for its results. */
  async finishWithMistakes(count: number, mistype: (text: string) => string): Promise<void> {
    await this.type(mistype((await this.letters()).slice(0, count)));
    await this.page.keyboard.press("Escape");
    await expect(this.figure("Speed")).toBeVisible();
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
