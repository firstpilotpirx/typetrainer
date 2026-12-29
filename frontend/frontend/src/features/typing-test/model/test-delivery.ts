import type { FinishTestRequest, KeyEventRequest, ResultsResponse, StartedTestRequest } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { TrainerCalls } from "./trainer-calls";

interface DeliveryListener {
  readonly onOutcome: (outcome: CallOutcome<unknown>) => void;
  readonly onResults: (results: ResultsResponse) => void;
}

/** Brings the keys and the end of one test to the trainer; what is not confirmed is kept and sent again. */
export class TestDelivery {
  private waiting: readonly KeyEventRequest[] = [];
  private start: StartedTestRequest | undefined;
  private ending: FinishTestRequest | undefined;
  private left = false;
  private over = false;
  private busy = false;

  constructor(
    private readonly test: string,
    private readonly calls: Pick<TrainerCalls, "recordKeys" | "finishTest">,
    private readonly listener: DeliveryListener,
  ) {}

  /** Nothing is left to bring, now and later. */
  get settled(): boolean {
    return this.over || (this.left && this.waiting.length === 0);
  }

  /** The first letter was typed; the trainer learns it with the first keys. */
  begin(start: StartedTestRequest): void {
    this.start = start;
  }

  add(key: KeyEventRequest): void {
    this.waiting = [...this.waiting, key];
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
    if (this.waiting.length > 0) return (await this.sendKeys(false)) && (this.ending !== undefined || this.left);
    if (this.ending !== undefined) await this.finish(this.ending);
    return false;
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
