import type { ChangePageSettingsRequest, PageSettingsResponse, ResultsResponse } from "../../../shared/api";
import type { Clock } from "../../../shared/clock";
import type { CallOutcome } from "../../../shared/call-outcome";
import { askForTest } from "./ask-for-test";
import { isLetterName, isShortcut, type KeyPress } from "./key-name";
import type { LessonWish, NewTest, StepsWish, Wish } from "./new-test";
import { PageChoices } from "./page-choices";
import { type DeliveryListener, TestDelivery } from "./test-delivery";
import { STEPS_LENGTH, USUAL_LENGTH } from "./test-length";
import type { TrainerCalls } from "./trainer-calls";
import { type ShownTest, TypedTest } from "./typed-test";

const LOOK_AT_CLOCK_MS = 100;
const SEND_KEYS_MS = 1000;
const CHECK_TRAINER_MS = 2000;

/** What the screen shows. */
export interface TypingView extends Pick<PageSettingsResponse, "keyboard" | "layout">, Wish {
  readonly test: ShownTest | undefined;
  /** The results of the last test, until the next one comes. */
  readonly results: ResultsResponse | undefined;
  /** The id of the last test with results. */
  readonly finished: string | undefined;
  /** The chosen length of such tests, in seconds; practice by steps has its own, and a lesson has none. */
  readonly seconds: number;
  /** The next texts need Enter at the end of a line. */
  readonly enterAtLineEnd: boolean;
  /** There is no test until one is started: the user chooses what to train. */
  readonly resting: boolean;
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer refused the last call. */
  readonly trouble: string | undefined;
}

/** The tests of the user, one after another, and what the trainer says about them. */
export class TypingSession {
  private view: TypingView = {
    test: undefined,
    results: undefined,
    finished: undefined,
    seconds: USUAL_LENGTH,
    enterAtLineEnd: false,
    keyboard: "standard",
    layout: "qwerty",
    lesson: undefined,
    steps: undefined,
    resting: false,
    silent: false,
    trouble: undefined,
  };
  private readonly listeners = new Set<() => void>();
  private test: TypedTest | undefined;
  private deliveries: readonly TestDelivery[] = [];
  private readonly lengths = { test: USUAL_LENGTH, steps: STEPS_LENGTH };
  /** Counts the wishes for a test, so an answer to an earlier wish is dropped. */
  private wish = 0;
  /** The last wish has no test yet. */
  private wanted = false;
  private loading = false;
  private readonly choices: PageChoices;

  constructor(
    private readonly calls: TrainerCalls,
    private readonly clock: Clock,
  ) {
    this.choices = new PageChoices(calls, {
      onChoice: (change) => {
        this.takeChoices(change);
      },
      onOutcome: (outcome) => {
        this.note(outcome);
      },
    });
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  readonly getView = (): TypingView => this.view;

  /** Asks for the first test and keeps the time and the trainer in sight until the returned function is called. */
  open(): () => void {
    const timers = [
      setInterval(() => {
        if (this.test?.checkTime() === true) this.showTest();
      }, LOOK_AT_CLOCK_MS),
      setInterval(() => {
        this.deliver();
      }, SEND_KEYS_MS),
      setInterval(() => {
        void this.checkTrainer();
      }, CHECK_TRAINER_MS),
    ];
    this.newTest();
    this.choices.bringUpToDate();
    return () => {
      timers.forEach(clearInterval);
    };
  }

  /** Begins with normal tests. */
  start(): void {
    this.change({ lesson: undefined, steps: undefined, seconds: this.lengths.test, resting: false });
    this.newTest();
  }

  /** Begins with practice of mistakes by steps. */
  practise(steps: StepsWish): void {
    this.change({ lesson: undefined, steps, seconds: this.lengths.steps, resting: false });
    this.newTest();
  }

  /** Begins with a lesson. */
  learn(lesson: LessonWish): void {
    this.change({ lesson, steps: undefined, resting: false });
    this.newTest();
  }

  /** Leaves the test and gives no other one until the next start. */
  rest(): void {
    this.test?.leave();
    this.test = undefined;
    this.wish += 1;
    this.wanted = false;
    this.loading = false;
    this.change({ resting: true, test: undefined, results: undefined, trouble: undefined });
  }

  /** Another test of the same kind instead of this one. */
  newTest(): void {
    this.test?.leave();
    this.wish += 1;
    this.wanted = true;
    void this.load();
  }

  chooseLength(seconds: number): void {
    this.lengths[this.view.steps === undefined ? "test" : "steps"] = seconds;
    this.change({ seconds });
    this.newTest();
  }

  /** The text needs Enter at the end of a line, or a space there as between other words. */
  chooseEnterAtLineEnd(enterAtLineEnd: boolean): void {
    this.choices.choose({ enter_at_line_end: enterAtLineEnd });
  }

  /** The letters are shown on another keyboard or in another layout. */
  chooseKeyboard(change: Pick<ChangePageSettingsRequest, "keyboard" | "layout">): void {
    this.choices.choose(change);
  }

  /** Takes a key; whether the browser must leave it alone. */
  press(key: KeyPress): boolean {
    if (this.view.resting) return false;
    if (key.key === "Tab" && !isShortcut(key)) {
      if (!key.repeat) this.newTest();
      return true;
    }
    if (this.test === undefined) return false;
    const name = this.test.nameOf(key);
    if (key.key === "Escape" && !isShortcut(key)) this.test.stop();
    else this.test.press(key);
    this.showTest();
    return isLetterName(name) || name === "Backspace";
  }

  release(key: KeyPress): void {
    this.test?.release(key);
  }

  /** The page is hidden and may be closed. */
  hide(): void {
    for (const delivery of this.deliveries) void delivery.sendBeforeClosing();
  }

  private async load(): Promise<void> {
    const { wish } = this;
    this.loading = true;
    const outcome = await askForTest(this.calls, this.view, this.view.seconds);
    if (wish !== this.wish) return;
    this.loading = false;
    if (outcome.kind === "done") {
      this.wanted = false;
      this.begin(outcome.value);
    }
    this.note(outcome);
  }

  private begin(test: NewTest): void {
    const listener: DeliveryListener = {
      onOutcome: (outcome) => {
        this.note(outcome);
      },
      onResults: (results) => {
        if (typed !== this.test) return;
        this.test = undefined;
        this.change({ results, finished: test.id, test: undefined });
      },
      onLine: (line) => {
        if (line.done === true) typed.finish();
        else typed.addLine(line);
        if (typed === this.test) this.showTest();
      },
    };
    const delivery = new TestDelivery(test.id, this.calls, listener, test.steps?.lines.length);
    const typed: TypedTest = new TypedTest(test, delivery, this.clock, this.view.enterAtLineEnd);
    this.test = typed;
    this.deliveries = [...this.deliveries.filter(({ settled }) => !settled), delivery];
    this.change({ test: typed.show(), results: undefined });
  }

  private takeChoices(change: ChangePageSettingsRequest): void {
    const { keyboard = this.view.keyboard, layout = this.view.layout } = change;
    const { enter_at_line_end: enterAtLineEnd = this.view.enterAtLineEnd } = change;
    const isNewLineEnd = enterAtLineEnd !== this.view.enterAtLineEnd;
    this.change({ keyboard, layout, enterAtLineEnd });
    if (!isNewLineEnd) return;
    this.test?.endLinesWith(enterAtLineEnd);
    this.showTest();
  }

  private deliver(): void {
    for (const delivery of this.deliveries) void delivery.deliver();
  }

  private async checkTrainer(): Promise<void> {
    const { kind } = await this.calls.checkTrainer();
    this.change({ silent: kind === "silent" });
    if (kind === "silent") return;
    this.choices.bringUpToDate();
    if (this.wanted && !this.loading) void this.load();
  }

  private note(outcome: CallOutcome<unknown>): void {
    const silent = outcome.kind === "silent";
    const trouble = outcome.kind === "refused" ? outcome.message : undefined;
    this.change({ silent, trouble: silent ? this.view.trouble : trouble });
  }

  private showTest(): void {
    if (this.test !== undefined) this.change({ test: this.test.show() });
  }

  private change(change: Partial<TypingView>): void {
    this.view = { ...this.view, ...change };
    this.listeners.forEach((listener) => {
      listener();
    });
  }
}
