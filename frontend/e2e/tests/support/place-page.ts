import type { Page } from "@playwright/test";
import { openPlace, type Place } from "./menu";
import { TypingPage } from "./typing-page";

/** A place of the menu where something to type is chosen. */
export abstract class PlacePage {
  protected readonly typing: TypingPage;

  protected constructor(
    protected readonly page: Page,
    private readonly place: Place,
  ) {
    this.typing = new TypingPage(page);
  }

  /** Opens the page and goes from its first test to the place. */
  async open(): Promise<void> {
    await this.typing.open();
    await this.openAgain();
  }

  /** Opens the place from the menu and waits for what it offers. */
  async openAgain(): Promise<void> {
    await openPlace(this.page, this.place);
    await this.waitForChoice();
  }

  /** Waits until something can be chosen. */
  protected abstract waitForChoice(): Promise<void>;
}
