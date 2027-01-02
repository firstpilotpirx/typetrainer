import type { AddLineResponse, FinishTestRequest } from "../../../shared/api";
import type { Clock } from "../../../shared/clock";
import { isLetterName, type KeyPress, keyName } from "./key-name";
import { KeyRecorder } from "./key-recorder";
import type { LetterLookEnum } from "./letter-look-enum";
import type { NewTest } from "./new-test";
import { type ShownSteps, StepsText } from "./steps-text";
import type { TestDelivery } from "./test-delivery";
import { type TextLine, textLines } from "./text-lines";
import type { LetterPlace } from "./text-places";
import {
  beginTyping,
  growText,
  letterLook,
  removeLetter,
  typeLetter,
  type TypingState,
  wrongLetter,
} from "./typing-state";

const MS_PER_SECOND = 1000;

/** The test on the screen. */
export interface ShownTest {
  readonly lines: readonly TextLine[];
  readonly cursor: number;
  /** The letter to type now; nothing after the whole text. */
  readonly next: string | undefined;
  readonly lookOf: (place: number) => LetterLookEnum;
  /** The wrong letter to show at a place, if one stands there. */
  readonly wrongLetterAt: (place: number) => string | undefined;
  readonly secondsLeft: number;
  /** The time of a lesson, which has no length to choose; nothing in other tests. */
  readonly secondsPassed: number | undefined;
  readonly started: boolean;
  /** What the line under the cursor trains in practice by steps or a lesson. */
  readonly steps: ShownSteps | undefined;
}

/** One test while the user types it: it lasts from the first letter to its end. */
export class TypedTest {
  private lines: readonly TextLine[];
  private state: TypingState;
  private startedAt: number | undefined;
  private lastKeyAt = 0;
  private ended = false;
  private secondsLeft: number;
  private readonly recorder = new KeyRecorder();
  private readonly growing: StepsText | undefined;

  constructor(
    private readonly test: NewTest,
    private readonly delivery: TestDelivery,
    private readonly clock: Clock,
    private enterAtLineEnd: boolean,
  ) {
    this.growing = test.steps && new StepsText(test.steps);
    this.lines = this.layOut();
    this.state = beginTyping(this.lines);
    this.secondsLeft = test.seconds;
  }

  /** The first letter was typed and the test is not over. */
  get underWay(): boolean {
    return this.startedAt !== undefined && !this.ended;
  }

  /** Nothing is typed yet, and the text trains letters, which go by the layout. */
  get waitsWithLetters(): boolean {
    return this.startedAt === undefined && this.test.steps?.spots.some(({ what }) => what === "letters") === true;
  }

  /** The letter under the cursor, if the text is not over. */
  get next(): string | undefined {
    return this.state.places.at(this.state.typed.length)?.letter;
  }

  show(): ShownTest {
    const { state, next } = this;
    return {
      lines: this.lines,
      cursor: state.typed.length,
      next,
      lookOf: (place) => letterLook(state, place),
      wrongLetterAt: (place) => wrongLetter(state, place),
      secondsLeft: this.secondsLeft,
      secondsPassed: this.test.steps?.lesson ? this.test.seconds - this.secondsLeft : undefined,
      started: this.startedAt !== undefined,
      steps: this.growing?.show(this.endedLines()),
    };
  }

  /** Ends the lines another way; a text under way stays as it is. */
  endLinesWith(enterAtLineEnd: boolean): void {
    if (this.startedAt !== undefined) return;
    this.enterAtLineEnd = enterAtLineEnd;
    this.lines = this.layOut();
    this.state = beginTyping(this.lines);
  }

  /** Puts another line under the text. */
  addLine(line: AddLineResponse): void {
    this.growing?.add(line);
    this.lines = this.layOut();
    this.state = growText(this.state, this.lines);
  }

  /** What the journal holds for a key pressed now. */
  nameOf(key: KeyPress): string {
    return keyName(key, this.place().letter, this.enterAtLineEnd);
  }

  press(key: KeyPress): void {
    this.checkTime();
    const typed = this.nameOf(key);
    if (this.ended || key.repeat || (this.startedAt === undefined && !isLetterName(typed))) return;
    const { places, typed: before, mistakes } = this.state;
    if (isLetterName(typed) && before.length === places.length) return;
    if (this.startedAt === undefined) this.begin();
    const correction = isLetterName(typed) && mistakes.has(before.length);
    if (typed === "Backspace") this.state = removeLetter(this.state);
    const place = this.place();
    if (isLetterName(typed)) this.state = typeLetter(this.state, typed);
    this.lastKeyAt = this.elapsed();
    this.delivery.add(this.recorder.press({ code: key.code, typed, place, atMs: this.lastKeyAt, correction }));
    if (this.growing !== undefined) this.delivery.needLines(this.growing.neededAt(this.endedLines()));
  }

  release(key: KeyPress): void {
    this.checkTime();
    if (this.ended || this.startedAt === undefined) return;
    const typed = this.nameOf(key);
    this.delivery.add(this.recorder.release({ code: key.code, typed, place: this.place(), atMs: this.elapsed() }));
  }

  /** Ends the test when its time is over; whether the screen changes. */
  checkTime(): boolean {
    if (this.ended || this.startedAt === undefined) return false;
    const left = Math.max(0, Math.ceil(this.test.seconds - this.elapsed() / MS_PER_SECOND));
    const changed = left !== this.secondsLeft;
    this.secondsLeft = left;
    if (left === 0) this.end({ ended: "time", elapsed_ms: this.test.seconds * MS_PER_SECOND });
    return changed;
  }

  /** Ends the test before its time, when it was begun. */
  stop(): void {
    this.checkTime();
    if (!this.ended && this.startedAt !== undefined) this.end({ ended: "stopped", elapsed_ms: this.elapsed() });
  }

  /** Ends a lesson at its last key: everything it trains has passed. */
  finish(): void {
    if (!this.ended) this.end({ ended: "stopped", elapsed_ms: this.lastKeyAt });
  }

  /** Gives the test up for another one. */
  leave(): void {
    this.ended = true;
    void this.delivery.leave();
  }

  private layOut(): readonly TextLine[] {
    return this.growing?.shownLines(this.enterAtLineEnd) ?? textLines(this.test.words, this.enterAtLineEnd);
  }

  /** How many lines are before the cursor. */
  private endedLines(): number {
    return this.lines.filter(({ start, letters }) => start + letters.length <= this.state.typed.length).length;
  }

  private begin(): void {
    this.startedAt = this.clock.elapsed();
    const { seconds, words, steps } = this.test;
    this.delivery.begin({
      seconds,
      words: [...words],
      started_at: this.clock.dateTime(),
      ...(steps && { steps }),
    });
  }

  private end(ending: FinishTestRequest): void {
    this.ended = true;
    void this.delivery.end(ending);
  }

  private elapsed(): number {
    return Math.floor(this.clock.elapsed() - (this.startedAt ?? 0));
  }

  /** The place of the cursor, or the last one after the whole text. */
  private place(): LetterPlace {
    const { places, typed } = this.state;
    return places.at(typed.length) ?? places.at(-1) ?? { letter: " ", word: 0, position: 0 };
  }
}
