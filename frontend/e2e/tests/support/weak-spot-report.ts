import type { Locator, Page } from "@playwright/test";

const PRACTISE = "Practise ";

/** The weak spots under the results of a test. */
export class WeakSpotReport {
  readonly practiseAll: Locator;
  private readonly report: Locator;

  constructor(page: Page) {
    this.report = page.getByRole("region", { name: "Weak spots" });
    this.practiseAll = page.getByRole("button", { name: "Practise weak spots", exact: true });
  }

  /** The card of a kind. */
  kind(name: "Letters" | "Combinations" | "Words" | "Numbers and symbols"): Locator {
    return this.report.getByRole("group", { name, exact: true });
  }

  /** The button of a listed spot. */
  spot(name: string): Locator {
    return this.report.getByRole("button", { name: PRACTISE + name, exact: true });
  }

  /** The combinations listed now, the weakest first. */
  async combinations(): Promise<string[]> {
    const buttons = await this.kind("Combinations").getByRole("button").all();
    const labels = await Promise.all(buttons.map((button) => button.getAttribute("aria-label")));
    return labels.map((label) => (label ?? "").slice(PRACTISE.length));
  }
}
