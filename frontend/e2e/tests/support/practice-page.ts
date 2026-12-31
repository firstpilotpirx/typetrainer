import { expect, type Locator, type Page } from "@playwright/test";
import { TypingPage } from "./typing-page";

/** The choice of what to train. */
export class PracticePage {
  readonly kinds: Locator;
  readonly startButton: Locator;

  constructor(private readonly page: Page) {
    this.kinds = page.getByRole("radiogroup", { name: "What to train" });
    this.startButton = page.getByRole("button", { name: "Start" });
  }

  /** Opens the page and goes from its first test to the choice. */
  async open(): Promise<void> {
    await new TypingPage(this.page).open();
    await this.openAgain();
  }

  /** Opens the choice from the menu and waits for the groups. */
  async openAgain(): Promise<void> {
    await this.page.getByRole("button", { name: "Practice", exact: true }).click();
    await expect(this.startButton).toBeEnabled();
  }

  /** Chooses a mode, a kind or a group by its name. */
  async choose(name: string): Promise<void> {
    await this.page.getByRole("main").locator("label").getByText(name, { exact: true }).click();
  }

  item(name: string): Locator {
    return this.page.getByRole("button", { name, exact: true });
  }

  /** The kind, its group and one single item are still chosen. */
  async expectChosen(kind: string, group: string, item: string): Promise<void> {
    await expect(this.page.getByRole("radio", { name: kind })).toBeChecked();
    await expect(this.page.getByRole("radio", { name: group })).toBeChecked();
    await expect(this.item(item)).toHaveAttribute("aria-pressed", "true");
  }

  /** Starts the practice and waits for its text. */
  async start(): Promise<void> {
    await this.startButton.click();
    await new TypingPage(this.page).text.waitFor();
  }
}
