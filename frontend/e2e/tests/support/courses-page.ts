import type { Locator, Page } from "@playwright/test";
import { untilKept } from "./kept-choice";
import { PlacePage } from "./place-page";

/** The courses and their lessons. */
export class CoursesPage extends PlacePage {
  /** The cards of the courses. */
  readonly courses: Locator;
  readonly severalSwitch: Locator;
  /** What the last lesson reached, in its results. */
  readonly reached: Locator;

  constructor(page: Page) {
    super(page, "Courses");
    this.courses = page.getByRole("group", { name: "Courses" }).getByRole("button");
    this.severalSwitch = page.locator("label").filter({ hasText: "Pick several" });
    this.reached = page.getByRole("list", { name: "Lesson" }).getByRole("listitem");
  }

  protected async waitForChoice(): Promise<void> {
    await this.courses.first().waitFor();
  }

  course(name: string): Locator {
    return this.courses.filter({ hasText: name });
  }

  /** Every lesson of a part. */
  lessonsOf(part: string): Locator {
    return this.page.getByRole("group", { name: part, exact: true }).getByRole("button");
  }

  /** The names on the tiles of a part. */
  namesOf(part: string): Locator {
    return this.lessonsOf(part).locator("span:first-child");
  }

  layout(name: string): Locator {
    return this.page.getByRole("radio", { name, exact: true });
  }

  /** Chooses the layout of the letters by its name and waits until the trainer kept it. */
  async chooseLayout(name: string): Promise<void> {
    const layouts = this.page.getByRole("radiogroup", { name: "Layout" });
    await untilKept(this.page, () => layouts.getByText(name, { exact: true }).click());
  }

  /** The tile of a lesson; its name holds how far the user came. */
  lesson(name: string): Locator {
    return this.page.getByRole("main").locator(`button[aria-label^="${name}, "]`);
  }

  /** The button that starts the picked lessons or the next one. */
  get startButton(): Locator {
    return this.page.getByRole("button", { name: /^(Start \d+ lessons?|Continue: .+)$/ });
  }

  /** Starts a lesson of the open course and waits for its text. */
  async start(name: string): Promise<void> {
    await this.lesson(name).click();
    await this.typing.text.waitFor();
  }
}
