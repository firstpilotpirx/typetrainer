import type { ZodMiniType } from "zod/mini";
import { ErrorResponse } from "..";
import { AnswerRefusedError } from "./answer-refused-error";
import { TrainerSilentError } from "./trainer-silent-error";

const NO_CONTENT = 204;

export interface ApiCall<Answer> {
  readonly method: "GET" | "POST" | "PUT";
  readonly path: string;
  readonly body?: unknown;
  /** What the answer must look like. */
  readonly answer: ZodMiniType<Answer>;
  /** The call goes on after the page is closed. */
  readonly keepalive?: boolean;
}

/** The one way from the page to the trainer. */
export class FetchApiClient {
  /**
   * The checked answer to a call.
   *
   * @throws TrainerSilentError when nobody answers
   * @throws AnswerRefusedError when the trainer refuses the call
   */
  async call<Answer>({ method, path, body, answer, keepalive = false }: ApiCall<Answer>): Promise<Answer> {
    const response = await this.send(path, {
      method,
      keepalive,
      ...(body === undefined ? {} : { body: JSON.stringify(body), headers: { "Content-Type": "application/json" } }),
    });
    if (!response.ok) throw await this.refusal(response);
    return answer.parse(response.status === NO_CONTENT ? undefined : await response.json());
  }

  private async send(path: string, request: RequestInit): Promise<Response> {
    try {
      return await fetch(path, request);
    } catch (error) {
      throw new TrainerSilentError(error);
    }
  }

  private async refusal(response: Response): Promise<AnswerRefusedError> {
    const reason = ErrorResponse.safeParse(await response.json().catch(() => undefined));
    return new AnswerRefusedError(response.status, reason.success ? reason.data.message : response.statusText);
  }
}
