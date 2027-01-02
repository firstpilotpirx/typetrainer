import type { Locator, Page } from "@playwright/test";
import { untilKept } from "./kept-choice";

/** The place of the home row on a standard keyboard: under the digits and the upper row. */
const HOME_ROW = 2;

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
    const keys = this.picture.getByRole("group", { name: "Rows" }).locator("> *");
    const placed = await keys.evaluateAll((all) =>
      all.map((key) => {
        const { x, y } = key.getBoundingClientRect();
        return { sign: key.textContent.slice(0, 1), x, y };
      }),
    );
    const rows = [...new Set(placed.map(({ y }) => y))].toSorted((one, other) => one - other);
    const home = placed.filter(({ y }) => y === rows.at(HOME_ROW)).toSorted((one, other) => one.x - other.x);
    return home
      .map(({ sign }) => sign)
      .filter((sign) => /[a-z]/.test(sign))
      .join("");
  }
}
