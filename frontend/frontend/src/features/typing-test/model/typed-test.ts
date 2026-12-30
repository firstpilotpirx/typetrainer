import type { FinishTestRequest, PracticeRequest, StartTimedTestResponse } from "../../../shared/api";
import type { Clock } from "../../../shared/clock";
import { isLetterName, type KeyPress, keyName } from "./key-name";
import { KeyRecorder } from "./key-recorder";
import type { LetterLookEnum } from "./letter-look-enum";
import type { TestDelivery } from "./test-delivery";
import { type TextLine, textLines } from "./text-lines";
import type { LetterPlace } from "./text-places";
import { beginTyping, letterLook, removeLetter, typeLetter, type TypingState } from "./typing-state";

const MS_PER_SECOND = 1000;

/** The test on the screen. */
export interface ShownTest {
  readonly lines: readonly TextLine[];
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  readonly secondsLeft: number;
  readonly started: boolean;
}

/** One test while the user types it: it lasts from the first letter to its end. */
export class TypedTest {
  private lines: readonly TextLine[];
  private state: TypingState;
  private startedAt: number | undefined;
  private ended = false;
  private secondsLeft: number;
  private readonly recorder = new KeyRecorder();

  constructor(
    private readonly test: StartTimedTestResponse,
    private readonly delivery: TestDelivery,
    private readonly clock: Clock,
    private enterAtLineEnd: boolean,
    private readonly practice?: PracticeRequest,
  ) {
    this.lines = textLines(test.words, enterAtLineEnd);
    this.state = beginTyping(this.lines);
    this.secondsLeft = test.seconds;
  }

  show(): ShownTest {
    const { state } = this;
    return {
      lines: this.lines,
      cursor: state.typed.length,
      lookOf: (place) => letterLook(state, place),
      secondsLeft: this.secondsLeft,
      started: this.startedAt !== undefined,
    };
  }

  /** Ends the lines another way; a text under way stays as it is. */
  endLinesWith(enterAtLineEnd: boolean): void {
    if (this.startedAt !== undefined) return;
    this.enterAtLineEnd = enterAtLineEnd;
    this.lines = textLines(this.test.words, enterAtLineEnd);
    this.state = beginTyping(this.lines);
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
    this.delivery.add(this.recorder.press({ code: key.code, typed, place, atMs: this.elapsed(), correction }));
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

  /** Gives the test up for another one. */
  leave(): void {
    this.ended = true;
    void this.delivery.leave();
  }

  private begin(): void {
    this.startedAt = this.clock.elapsed();
    const { seconds, words } = this.test;
    const practice = this.practice === undefined ? {} : { practice: this.practice };
    this.delivery.begin({ seconds, words, started_at: this.clock.dateTime(), ...practice });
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
