import { expect, type Locator, type Page } from "@playwright/test";

/** The progress over a period and the tables of letters, combinations and words. */
export class StatisticsPage {
  readonly progress: Locator;
  readonly showEverything: Locator;

  constructor(private readonly page: Page) {
    this.progress = page.getByRole("img");
    this.showEverything = page.getByRole("button", { name: "Show everything" });
  }

  /** Opens the statistics from the menu and waits for them. */
  async open(): Promise<void> {
    await this.page.getByRole("button", { name: "Statistics", exact: true }).click();
    await expect(this.count).toBeVisible();
  }

  /** How many tests are counted. */
  get count(): Locator {
    return this.page.getByText(/^\d+ (test|exercise)s?$/);
  }

  /** Chooses a period, a kind or a length of combinations by its name. */
  async choose(name: string): Promise<void> {
    await this.page.getByRole("radiogroup").getByText(name, { exact: true }).click();
  }

  /** Opens one of the views and waits for its table. */
  async openView(name: "Weak spots" | "History"): Promise<void> {
    await this.choose(name);
    await expect(this.page.getByRole("table")).toBeVisible();
  }

  /** The row of a weak letter, combination or word. */
  weakSpot(name: string): Locator {
    return this.page.getByRole("row").filter({ has: this.spot(name) });
  }

  /** The tests of the history, the newest first. */
  get tests(): Locator {
    return this.page.getByRole("table", { name: "Tests" }).getByRole("button", { name: /, \d\d:\d\d$/ });
  }

  /** One of the three numbers. */
  figure(name: "Speed" | "Accuracy" | "Consistency"): Locator {
    return this.page.locator("button[aria-pressed]").filter({ hasText: name });
  }

  table(name: "Letters" | "Combinations" | "Words"): Locator {
    return this.page.getByRole("table", { name });
  }

  /** A letter, combination or word in its table. */
  spot(name: string): Locator {
    return this.page.getByRole("button", { name, exact: true });
  }
}
