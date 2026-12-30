import type { CallOutcome } from "../../../shared/call-outcome";
import type { TrainerCalls } from "./trainer-calls";

interface ChoiceListener {
  readonly onChoice: (enterAtLineEnd: boolean) => void;
  /** What became of a choice that was sent. */
  readonly onOutcome: (outcome: CallOutcome<unknown>) => void;
}

/** Whether a line ends with Enter: what the trainer keeps, until the user chooses. */
export class LineEndChoice {
  private known = false;
  private loading = false;
  private sending = false;
  /** The last choice the trainer did not get yet. */
  private unsent: boolean | undefined;

  constructor(
    private readonly calls: Pick<TrainerCalls, "loadPageSettings" | "keepPageSettings">,
    private readonly listener: ChoiceListener,
  ) {}

  /** Asks for the kept choice, or sends the user's own one, unless that is done. */
  bringUpToDate(): void {
    if (!this.known && !this.loading) void this.load();
    void this.send();
  }

  choose(enterAtLineEnd: boolean): void {
    this.known = true;
    this.unsent = enterAtLineEnd;
    this.listener.onChoice(enterAtLineEnd);
    void this.send();
  }

  private async load(): Promise<void> {
    this.loading = true;
    const outcome = await this.calls.loadPageSettings();
    this.loading = false;
    // The user may have chosen before the answer.
    if (this.known || outcome.kind === "silent") return;
    this.known = true;
    if (outcome.kind === "done") this.listener.onChoice(outcome.value.enter_at_line_end);
  }

  /** One choice at a time, so the last one is kept. */
  private async send(): Promise<void> {
    if (this.sending) return;
    this.sending = true;
    let reached = true;
    while (reached && this.unsent !== undefined) reached = await this.sendOne(this.unsent);
    this.sending = false;
  }

  /** Whether the trainer answered; a choice it did not get waits for the next time. */
  private async sendOne(choice: boolean): Promise<boolean> {
    this.unsent = undefined;
    const outcome = await this.calls.keepPageSettings({ enter_at_line_end: choice });
    this.listener.onOutcome(outcome);
    if (outcome.kind !== "silent") return true;
    this.unsent ??= choice;
    return false;
  }
}
