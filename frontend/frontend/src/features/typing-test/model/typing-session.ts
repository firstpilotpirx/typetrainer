import type { ResultsResponse, StartTestResponse } from "../../../shared/api";
import type { Clock } from "../../../shared/clock";
import type { CallOutcome } from "./call-outcome";
import { isLetterName, isShortcut, type KeyPress, keyName } from "./key-name";
import { TestDelivery } from "./test-delivery";
import { TEST_LENGTHS, type TestSeconds } from "./test-length";
import type { TrainerCalls } from "./trainer-calls";
import { type ShownTest, TypedTest } from "./typed-test";

const LOOK_AT_CLOCK_MS = 100;
const SEND_KEYS_MS = 1000;
const CHECK_TRAINER_MS = 2000;

/** What the screen shows. */
export interface TypingView {
  readonly test: ShownTest | undefined;
  /** The results of the last test, until the next one comes. */
  readonly results: ResultsResponse | undefined;
  /** The chosen length of the tests. */
  readonly seconds: TestSeconds;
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
    seconds: TEST_LENGTHS[0],
    silent: false,
    trouble: undefined,
  };
  private readonly listeners = new Set<() => void>();
  private test: TypedTest | undefined;
  private deliveries: readonly TestDelivery[] = [];
  /** Counts the wishes for a test, so an answer to an earlier wish is dropped. */
  private wish = 0;
  /** The last wish has no test yet. */
  private wanted = false;
  private loading = false;

  constructor(
    private readonly calls: TrainerCalls,
    private readonly clock: Clock,
  ) {}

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
    return () => {
      timers.forEach(clearInterval);
    };
  }

  /** Another test of the chosen length instead of this one. */
  newTest(): void {
    this.test?.leave();
    this.wish += 1;
    this.wanted = true;
    void this.load();
  }

  chooseLength(seconds: TestSeconds): void {
    this.change({ seconds });
    this.newTest();
  }

  /** Takes a key; whether the browser must leave it alone. */
  press(key: KeyPress): boolean {
    if (key.key === "Tab" && !isShortcut(key)) {
      if (!key.repeat) this.newTest();
      return true;
    }
    if (this.test === undefined) return false;
    if (key.key === "Escape" && !isShortcut(key)) this.test.stop();
    else this.test.press(key);
    this.showTest();
    const name = keyName(key);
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
    const outcome = await this.calls.startTest(this.view.seconds);
    if (wish !== this.wish) return;
    this.loading = false;
    if (outcome.kind === "done") {
      this.wanted = false;
      this.begin(outcome.value);
    }
    this.note(outcome);
  }

  private begin(test: StartTestResponse): void {
    const delivery: TestDelivery = new TestDelivery(test.id, this.calls, {
      onOutcome: (outcome) => {
        this.note(outcome);
      },
      onResults: (results) => {
        if (typed !== this.test) return;
        this.test = undefined;
        this.change({ results, test: undefined });
      },
    });
    const typed = new TypedTest(test, delivery, this.clock);
    this.test = typed;
    this.deliveries = [...this.deliveries.filter(({ settled }) => !settled), delivery];
    this.change({ test: typed.show(), results: undefined });
  }

  private deliver(): void {
    for (const delivery of this.deliveries) void delivery.deliver();
  }

  private async checkTrainer(): Promise<void> {
    const { kind } = await this.calls.checkTrainer();
    this.change({ silent: kind === "silent" });
    if (kind !== "silent" && this.wanted && !this.loading) void this.load();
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
