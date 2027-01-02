import type { ChangePageSettingsRequest } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { TrainerCalls } from "./trainer-calls";

interface ChoiceListener {
  /** Choices to show from now on; one that is left out stays as it is. */
  readonly onChoice: (change: ChangePageSettingsRequest) => void;
  /** What became of a change that was sent. */
  readonly onOutcome: (outcome: CallOutcome<unknown>) => void;
}

/** Both changes in one; the newer one wins. */
function merged(
  older: ChangePageSettingsRequest,
  newer: ChangePageSettingsRequest | undefined,
): ChangePageSettingsRequest {
  return { ...older, ...newer };
}

/** The choices made on the page: what the trainer keeps, until the user chooses. */
export class PageChoices {
  private known = false;
  private loading = false;
  private sending = false;
  /** Everything the user chose since the page was opened. */
  private chosen: ChangePageSettingsRequest = {};
  /** The changes the trainer did not get yet. */
  private unsent: ChangePageSettingsRequest | undefined;

  constructor(
    private readonly calls: Pick<TrainerCalls, "loadPageSettings" | "keepPageSettings">,
    private readonly listener: ChoiceListener,
  ) {}

  /** The trainer did not take a change yet. */
  get pending(): boolean {
    return this.sending || this.unsent !== undefined;
  }

  /** Asks for the kept choices and sends the user's own ones, unless that is done. */
  bringUpToDate(): void {
    if (!this.known && !this.loading) void this.load();
    void this.send();
  }

  choose(change: ChangePageSettingsRequest): void {
    this.chosen = { ...this.chosen, ...change };
    this.unsent = { ...this.unsent, ...change };
    this.listener.onChoice(change);
    void this.send();
  }

  private async load(): Promise<void> {
    this.loading = true;
    const outcome = await this.calls.loadPageSettings();
    this.loading = false;
    if (outcome.kind === "silent") return;
    this.known = true;
    // The user may have chosen before the answer.
    if (outcome.kind === "done") this.listener.onChoice({ ...outcome.value, ...this.chosen });
  }

  /** One change at a time, so the last one is kept. */
  private async send(): Promise<void> {
    if (this.sending) return;
    this.sending = true;
    let reached = true;
    while (reached && this.unsent !== undefined) reached = await this.sendOne(this.unsent);
    this.sending = false;
  }

  /** Whether the trainer answered; a change it did not get waits for the next time. */
  private async sendOne(change: ChangePageSettingsRequest): Promise<boolean> {
    this.unsent = undefined;
    const outcome = await this.calls.keepPageSettings(change);
    this.listener.onOutcome(outcome);
    if (outcome.kind !== "silent") return true;
    this.unsent = merged(change, this.unsent);
    return false;
  }
}
