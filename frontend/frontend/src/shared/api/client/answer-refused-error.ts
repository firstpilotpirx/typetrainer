/** The trainer answered that it cannot do what the page asked. */
export class AnswerRefusedError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = "AnswerRefusedError";
  }
}
