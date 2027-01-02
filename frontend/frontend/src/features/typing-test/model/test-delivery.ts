import type {
  AddLineResponse,
  FinishTestRequest,
  KeyEventRequest,
  ResultsResponse,
  StartedTestRequest,
} from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { TrainerCalls } from "./trainer-calls";

export interface DeliveryListener {
  readonly onOutcome: (outcome: CallOutcome<unknown>) => void;
  readonly onResults: (results: ResultsResponse) => void;
  /** The next line of a text that grows, or the end of a lesson. */
  readonly onLine: (line: AddLineResponse) => void;
}

/** Brings the keys and the end of one test to the trainer and gets the lines it needs; what is not confirmed is kept and sent again. */
export class TestDelivery {
  private waiting: readonly KeyEventRequest[] = [];
  private start: StartedTestRequest | undefined;
  private ending: FinishTestRequest | undefined;
  private left = false;
  private over = false;
  private busy = false;
  /** The number of lines the text needs; the page holds `lines` of them. */
  private needed: number;

  constructor(
    private readonly test: string,
    private readonly calls: Pick<TrainerCalls, "recordKeys" | "finishTest" | "addLine">,
    private readonly listener: DeliveryListener,
    private lines = 0,
  ) {
    this.needed = lines;
  }

  /** Nothing is left to bring, now and later. */
  get settled(): boolean {
    return this.over || (this.left && this.waiting.length === 0);
  }

  /** Keys or the end of the test are not with the trainer. */
  get pending(): boolean {
    return !this.over && (this.waiting.length > 0 || this.ending !== undefined);
  }

  /** The first letter was typed; the trainer learns it with the first keys. */
  begin(start: StartedTestRequest): void {
    this.start = start;
  }

  add(key: KeyEventRequest): void {
    this.waiting = [...this.waiting, key];
  }

  /** The text needs so many lines; the trainer makes them from the keys, which go first. */
  needLines(needed: number): void {
    if (needed <= this.needed) return;
    this.needed = needed;
    void this.deliver();
  }

  end(ending: FinishTestRequest): Promise<void> {
    this.ending = ending;
    return this.deliver();
  }

  /** The user went to another test: this one stays unfinished, unless it has ended. */
  leave(): Promise<void> {
    this.left = this.ending === undefined;
    return this.deliver();
  }

  /** Sends what waits, one call at a time. */
  async deliver(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    let goesOn = true;
    while (goesOn) goesOn = await this.sendNext();
    this.busy = false;
  }

  /** The page may be closed: everything that waits goes at once. The trainer skips the keys it already has. */
  async sendBeforeClosing(): Promise<void> {
    if (this.waiting.length > 0 && !this.over) await this.sendKeys(true);
  }

  /** Whether there is more to send at once. */
  private async sendNext(): Promise<boolean> {
    if (this.over) return false;
    if (this.waiting.length > 0) return (await this.sendKeys(false)) && this.isWaiting();
    if (this.ending === undefined) return this.needsLine() && this.getLine();
    await this.finish(this.ending);
    return false;
  }

  private isWaiting(): boolean {
    return this.ending !== undefined || this.left || this.needsLine();
  }

  private needsLine(): boolean {
    return !this.left && this.lines < this.needed;
  }

  /** Whether the line came. */
  private async getLine(): Promise<boolean> {
    const outcome = await this.calls.addLine(this.test, this.lines);
    if (this.left) return this.waiting.length > 0;
    this.listener.onOutcome(outcome);
    // The keys still count when the trainer has no line for them.
    if (outcome.kind === "refused" && !outcome.again) this.needed = this.lines;
    if (outcome.kind !== "done") return false;
    if (outcome.value.done === true) this.needed = this.lines;
    else this.lines += 1;
    this.listener.onLine(outcome.value);
    return true;
  }

  private async sendKeys(closing: boolean): Promise<boolean> {
    const keys = [...this.waiting];
    const start = this.start === undefined ? {} : { start: this.start };
    const outcome = await this.calls.recordKeys(this.test, { ...start, keys }, closing);
    if (closing && outcome.kind === "silent") return false;
    this.note(outcome);
    if (outcome.kind !== "done") return false;
    const last = keys.at(-1)?.seq ?? 0;
    this.waiting = this.waiting.filter(({ seq }) => seq > last);
    this.start = undefined;
    return true;
  }

  private async finish(ending: FinishTestRequest): Promise<void> {
    const outcome = await this.calls.finishTest(this.test, ending);
    this.note(outcome);
    if (outcome.kind !== "done") return;
    this.over = true;
    this.listener.onResults(outcome.value);
  }

  private note(outcome: CallOutcome<unknown>): void {
    if (outcome.kind === "refused" && !outcome.again) this.over = true;
    this.listener.onOutcome(outcome);
  }
}
