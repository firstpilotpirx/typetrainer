import type { Locator, Page } from "@playwright/test";

/** What was typed in one test. */
export class ReviewPage {
  readonly text: Locator;
  readonly mistakes: Locator;
  /** Leads from the results to the review. */
  readonly open: Locator;

  constructor(private readonly page: Page) {
    this.text = page.getByRole("group", { name: "Typed text" });
    this.mistakes = page.getByRole("table", { name: "Mistakes" }).locator("tbody").getByRole("row");
    this.open = page.getByRole("button", { name: "What you typed" });
  }

  /** One of the numbers of correction. */
  number(name: "Mistakes" | "Corrected" | "Left wrong" | "Erased letters"): Locator {
    return this.page.getByRole("group", { name, exact: true });
  }

  /** The way back to the results or to the list. */
  back(to: "Results" | "All tests"): Locator {
    return this.page.getByRole("button", { name: `← ${to}` });
  }
}
