import type { Locator, Page } from "@playwright/test";
import { untilKept } from "./kept-choice";

/** The picture of the keyboard on the statistics page and under the results. */
export class KeyboardMap {
  readonly picture: Locator;
  readonly shape: Locator;

  constructor(private readonly page: Page) {
    this.picture = page.getByRole("region", { name: "Keyboard" });
    this.shape = this.picture.getByRole("combobox", { name: "Keyboard" });
  }

  /** Chooses the shape by its name and waits until the trainer kept it. */
  async chooseShape(name: string): Promise<void> {
    await untilKept(this.page, () => this.shape.selectOption(name));
  }

  /** Chooses the layout by its name and waits until the trainer kept it. */
  async chooseLayout(name: string): Promise<void> {
    const layouts = this.picture.getByRole("radiogroup");
    await untilKept(this.page, () => layouts.getByText(name, { exact: true }).click());
  }

  layout(name: string): Locator {
    return this.picture.getByRole("radio", { name, exact: true });
  }

  /** The key of a letter with numbers. */
  key(letter: string): Locator {
    return this.picture.getByRole("button", { name: `${letter}: ` });
  }

  /** The letters of the home row of a standard keyboard, from left to right. */
  async homeRow(): Promise<string> {
    const keys = this.picture.getByRole("group", { name: "Rows" }).locator("> div").nth(1).locator("> *");
    const signs = (await keys.allTextContents()).map((text) => text.slice(0, 1));
    return signs.filter((sign) => /[a-z]/.test(sign)).join("");
  }
}
