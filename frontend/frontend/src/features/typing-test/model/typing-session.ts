import type { ChangePageSettingsRequest, ResultsResponse } from "../../../shared/api";
import type { Clock } from "../../../shared/clock";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { ChosenKeyboard } from "../../../shared/keyboard";
import { askForTest } from "./ask-for-test";
import { HeldKeys } from "./held-keys";
import { isLetterName, isShortcut, type KeyPress } from "./key-name";
import type { LessonWish, NewTest, StepsWish, Wish } from "./new-test";
import { PageChoices } from "./page-choices";
import { type DeliveryListener, TestDelivery } from "./test-delivery";
import type { TrainerCalls } from "./trainer-calls";
import { type ShownTest, TypedTest } from "./typed-test";
import { type TypingStart, USUAL_START } from "./typing-start";

const LOOK_AT_CLOCK_MS = 100;
const SEND_KEYS_MS = 1000;
const CHECK_TRAINER_MS = 2000;

/** What the screen shows. */
export interface TypingView extends ChosenKeyboard, Wish {
  readonly test: ShownTest | undefined;
  /** The results of the last test, until the next one comes. */
  readonly results: ResultsResponse | undefined;
  /** The id of the last test with results. */
  readonly finished: string | undefined;
  /** The chosen length of such tests, in seconds; practice by steps has its own, and a lesson has none. */
  readonly seconds: number;
  /** The next texts need Enter at the end of a line. */
  readonly enterAtLineEnd: boolean;
  /** The keyboard is shown in lessons and practice by steps. */
  readonly keyboardInLessons: boolean;
  /** The keyboard is shown in normal tests. */
  readonly keyboardInTests: boolean;
  /** What each held key gave, and whether it is right. */
  readonly held: ReadonlyMap<string, boolean>;
  /** There is no test until one is started: the user chooses what to train. */
  readonly resting: boolean;
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Another version of the trainer answers than the one of this page. */
  readonly outdated: boolean;
  /** Why the trainer refused the last call. */
  readonly trouble: string | undefined;
}

function firstView({ lesson, steps, resting, lengths, layout = "qwerty" }: TypingStart): TypingView {
  return {
    test: undefined,
    results: undefined,
    finished: undefined,
    seconds: steps === undefined ? lengths.test : lengths.steps,
    enterAtLineEnd: false,
    keyboardInLessons: false,
    keyboardInTests: false,
    held: new Map(),
    keyboard: "standard",
    layout,
    lesson,
    steps,
    resting,
    silent: false,
    outdated: false,
    trouble: undefined,
  };
}

/** The tests of the user, one after another, and what the trainer says about them. */
export class TypingSession {
  private view: TypingView;
  private readonly listeners = new Set<() => void>();
  private test: TypedTest | undefined;
  private deliveries: readonly TestDelivery[] = [];
  private readonly lengths: { test: number; steps: number };
  /** The first version that answered. */
  private version: string | undefined;
  /** Counts the wishes for a test, so an answer to an earlier wish is dropped. */
  private wish = 0;
  /** The last wish has no test yet. */
  private wanted = false;
  private loading = false;
  private readonly choices: PageChoices;
  private readonly held = new HeldKeys();

  constructor(
    private readonly calls: TrainerCalls,
    private readonly clock: Clock,
    start = USUAL_START,
  ) {
    this.lengths = { ...start.lengths };
    this.view = firstView(start);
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

  /** Asks for the first test, unless the user rests, and keeps the time and the trainer in sight until the returned function is called. */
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
    if (!this.view.resting) this.newTest();
    this.choices.bringUpToDate();
    return () => {
      timers.forEach(clearInterval);
    };
  }

  /** With this start another session goes on where this one is, with a new text. */
  toStart(): TypingStart {
    const { lesson, steps, resting, layout } = this.view;
    return { lesson, steps, resting, lengths: { ...this.lengths }, layout };
  }

  /** Whether something the user typed or chose would be lost with the page. */
  isBusy(): boolean {
    return this.test?.underWay === true || this.choices.pending || this.deliveries.some(({ pending }) => pending);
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
    this.letGo();
    this.test = undefined;
    this.wish += 1;
    this.wanted = false;
    this.loading = false;
    this.change({ resting: true, test: undefined, results: undefined, trouble: undefined });
  }

  /** Another test of the same kind instead of this one. */
  newTest(): void {
    this.test?.leave();
    this.letGo();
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

  /** Shows the keyboard below this kind of text, or hides it. */
  showKeyboard(isShown: boolean): void {
    const { lesson, steps } = this.view;
    const isTest = lesson === undefined && steps === undefined;
    this.choices.choose(isTest ? { keyboard_in_tests: isShown } : { keyboard_in_lessons: isShown });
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
    this.held.press(key, name, this.test.next);
    if (key.key === "Escape" && !isShortcut(key)) this.test.stop();
    else this.test.press(key);
    this.showTest();
    return isLetterName(name) || name === "Backspace";
  }

  release(key: KeyPress): void {
    this.test?.release(key);
    this.held.release(key);
    this.change({ held: this.held.show() });
  }

  /** The releases of the held keys may not arrive any more. */
  letGo(): void {
    this.held.clear();
    this.change({ held: this.held.show() });
  }

  /** The page is hidden and may be closed. */
  hide(): void {
    this.letGo();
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
    const {
      enter_at_line_end: enterAtLineEnd = this.view.enterAtLineEnd,
      keyboard_in_lessons: keyboardInLessons = this.view.keyboardInLessons,
      keyboard_in_tests: keyboardInTests = this.view.keyboardInTests,
    } = change;
    const isNewLineEnd = enterAtLineEnd !== this.view.enterAtLineEnd;
    const isNewLayout = layout !== this.view.layout;
    this.change({ keyboard, layout, enterAtLineEnd, keyboardInLessons, keyboardInTests });
    if (isNewLayout && this.awaitsLetters()) this.newTest();
    if (!isNewLineEnd) return;
    this.test?.endLinesWith(enterAtLineEnd);
    this.showTest();
  }

  /** A text of letters waits for its first key or is on its way: it goes by the layout. */
  private awaitsLetters(): boolean {
    const { lesson, steps } = this.view;
    if (!this.wanted) return this.test?.waitsWithLetters === true;
    return lesson === undefined ? steps !== undefined : lesson.what === "letters";
  }

  private deliver(): void {
    for (const delivery of this.deliveries) void delivery.deliver();
  }

  private async checkTrainer(): Promise<void> {
    const outcome = await this.calls.checkTrainer();
    if (outcome.kind === "done") {
      this.version ??= outcome.value;
      this.change({ outdated: outcome.value !== this.version });
    }
    this.change({ silent: outcome.kind === "silent" });
    if (outcome.kind === "silent") return;
    this.choices.bringUpToDate();
    if (this.wanted && !this.loading) void this.load();
  }

  private note(outcome: CallOutcome<unknown>): void {
    const silent = outcome.kind === "silent";
    const trouble = outcome.kind === "refused" ? outcome.message : undefined;
    this.change({ silent, trouble: silent ? this.view.trouble : trouble });
  }

  private showTest(): void {
    if (this.test !== undefined) this.change({ test: this.test.show(), held: this.held.show() });
  }

  private change(change: Partial<TypingView>): void {
    this.view = { ...this.view, ...change };
    this.listeners.forEach((listener) => {
      listener();
    });
  }
}
