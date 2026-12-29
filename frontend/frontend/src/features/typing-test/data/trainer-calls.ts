import {
  RecordKeysResponse,
  ShowStatusResponse,
  FinishTestResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import { AnswerRefusedError, type ApiCall, FetchApiClient, TrainerSilentError } from "../../../shared/api/client";
import type { CallOutcome, TrainerCalls } from "../model";

/** From this status on the fault is the trainer's, and the same call may work later. */
const TRAINER_FAULT = 500;

const client = new FetchApiClient();

async function outcomeOf<Answer>(call: ApiCall<Answer>): Promise<CallOutcome<Answer>> {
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

/** The calls to the program that serves the page. */
export const trainerCalls: TrainerCalls = {
  startTest: (seconds) =>
    outcomeOf({ method: "POST", path: "/api/timed-tests", body: { seconds }, answer: StartTimedTestResponse }),
  recordKeys: async (test, body, closing) => {
    const path = `/api/tests/${test}/keys`;
    const outcome = await outcomeOf({ method: "POST", path, body, answer: RecordKeysResponse, keepalive: closing });
    return outcome.kind === "done" ? { kind: "done", value: undefined } : outcome;
  },
  finishTest: (test, body) =>
    outcomeOf({ method: "POST", path: `/api/tests/${test}/finish`, body, answer: FinishTestResponse }),
  checkTrainer: async () => {
    const outcome = await outcomeOf({ method: "GET", path: "/api/status", answer: ShowStatusResponse });
    return outcome.kind === "done" ? { kind: "done", value: undefined } : outcome;
  },
};
