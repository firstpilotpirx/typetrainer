import type { Locator, Page } from "@playwright/test";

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
    await this.kept(async () => {
      await this.shape.selectOption(name);
    });
  }

  /** Chooses the layout by its name and waits until the trainer kept it. */
  async chooseLayout(name: string): Promise<void> {
    await this.kept(async () => {
      await this.picture.getByRole("radiogroup").getByText(name, { exact: true }).click();
    });
  }

  layout(name: string): Locator {
    return this.picture.getByRole("radio", { name, exact: true });
  }

  /** The key of a letter with numbers. */
  key(letter: string): Locator {
    return this.picture.getByRole("button", { name: `${letter}: ` });
  }

  private async kept(choose: () => Promise<void>): Promise<void> {
    const answer = this.page.waitForResponse((response) => response.request().method() === "PUT");
    await choose();
    if (!(await answer).ok()) throw new Error("the trainer did not keep the choice");
  }
}
