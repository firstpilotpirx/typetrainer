import {
  RecordKeysResponse,
  ShowStatusResponse,
  FinishTestResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { TrainerCalls } from "../model";

/** The calls to the program that serves the page. */
export const trainerCalls: TrainerCalls = {
  startTest: (seconds, practice) => {
    const body = practice === undefined ? { seconds } : { seconds, practice };
    return outcomeOf({ method: "POST", path: "/api/timed-tests", body, answer: StartTimedTestResponse });
  },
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
