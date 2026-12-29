import type { CallOutcome } from "../../call-outcome";
import { AnswerRefusedError } from "./answer-refused-error";
import { type ApiCall, FetchApiClient } from "./fetch-api-client";
import { TrainerSilentError } from "./trainer-silent-error";

/** From this status on the fault is the trainer's, and the same call may work later. */
const TRAINER_FAULT = 500;

const client = new FetchApiClient();

/** Makes a call to the trainer and tells what became of it; it never throws. */
export async function outcomeOf<Answer>(call: ApiCall<Answer>): Promise<CallOutcome<Answer>> {
  try {
    return { kind: "done", value: await client.call(call) };
  } catch (error) {
    if (error instanceof TrainerSilentError) return { kind: "silent" };
    if (error instanceof AnswerRefusedError) {
      return { kind: "refused", message: error.message, again: error.status >= TRAINER_FAULT };
    }
    return { kind: "refused", message: "the page does not understand the answer; reload it", again: false };
  }
}
