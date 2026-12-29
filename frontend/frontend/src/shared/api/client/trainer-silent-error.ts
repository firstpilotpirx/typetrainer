/** The trainer does not answer: it was stopped, or never started. */
export class TrainerSilentError extends Error {
  constructor(cause: unknown) {
    super("the trainer does not answer", { cause });
    this.name = "TrainerSilentError";
  }
}
