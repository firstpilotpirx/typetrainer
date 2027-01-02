import type { Locator, Page } from "@playwright/test";
import { untilKept } from "./kept-choice";

/** The keyboard below the text, its switch and its choices. */
export class TypingKeyboard {
  readonly picture: Locator;
  /** The frame around the keys. */
  readonly frame: Locator;
  /** The switch as the user sees it, with its name. */
  readonly label: Locator;
  readonly shape: Locator;
  readonly layouts: Locator;
  /** The signs on the keys to press next. */
  readonly next: Locator;

  constructor(private readonly page: Page) {
    this.picture = page.getByRole("region", { name: "Keyboard" });
    this.frame = this.picture.locator("> div");
    this.label = page.locator("label").filter({ hasText: "Keyboard", visible: true });
    this.shape = page.getByRole("combobox", { name: "Keyboard" });
    this.layouts = page.getByRole("radiogroup", { name: "Layout" });
    this.next = this.picture.locator('[aria-current="true"]');
  }

  /** Shows the keyboard and waits until the trainer kept the choice. */
  async turnOn(): Promise<void> {
    await untilKept(this.page, () => this.label.click());
    await this.picture.waitFor();
  }

  /** Chooses the keyboard by its name, as a user who has the list in focus, and waits until the trainer kept it. */
  async chooseShape(name: string): Promise<void> {
    await this.shape.focus();
    await untilKept(this.page, () => this.shape.selectOption(name));
  }

  /** Chooses the layout by its name and waits until the trainer kept it. */
  async chooseLayout(name: string): Promise<void> {
    await untilKept(this.page, () => this.layouts.getByText(name, { exact: true }).click());
  }

  /** The keys held now that gave a right or a wrong letter. */
  held(as: "right" | "wrong"): Locator {
    return this.picture.locator(`[data-held="${as}"]`);
  }

  half(name: "Left half" | "Right half"): Locator {
    return this.picture.getByRole("group", { name });
  }
}
