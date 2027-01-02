import type { AddLineResponse, LadderLineResponse, LadderSpotResponse, LadderStartRequest } from "../../../shared/api";
import { type TextLine, trainerLines } from "./text-lines";

/** What the user trains on the line under the cursor. */
export interface ShownSteps extends Pick<LadderLineResponse, "name" | "step"> {
  /** Every trained mistake in the order of the turns. */
  readonly spots: readonly LadderSpotResponse[];
  /** The share of the last finished line, in thousandths of a percent, once it is known. */
  readonly lastRight: number | undefined;
}

/** The text of practice by steps or of a lesson: the trainer adds a line for every one that ends. */
export class StepsText {
  private lines: readonly LadderLineResponse[];
  /** The most lines that had ended; one that is ended again counts once. */
  private ended = 0;
  private lastRight: number | undefined;

  constructor(private readonly start: LadderStartRequest) {
    this.lines = start.lines;
  }

  add({ line, last_right: lastRight = this.lastRight }: AddLineResponse): void {
    this.lines = [...this.lines, line];
    this.lastRight = lastRight;
  }

  /** The lines of the screen. */
  shownLines(enterAtLineEnd: boolean): TextLine[] {
    return trainerLines(this.lines, enterAtLineEnd);
  }

  /** How many lines the text needs when the cursor stands at this line. */
  neededAt(line: number): number {
    this.ended = Math.max(this.ended, line);
    return this.start.lines.length + this.ended;
  }

  /** What is trained at this line, or at the last one while the text has no further. */
  show(line: number): ShownSteps | undefined {
    const current = this.lines.at(line) ?? this.lines.at(-1);
    if (current === undefined) return undefined;
    return { spots: this.start.spots, name: current.name, step: current.step, lastRight: this.lastRight };
  }
}
