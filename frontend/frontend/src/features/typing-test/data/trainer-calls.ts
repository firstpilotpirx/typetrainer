import * as zod from "zod/mini";
import {
  AddLineResponse,
  ChangePageSettingsResponse,
  RecordKeysResponse,
  ShowPageSettingsResponse,
  FinishTestResponse,
  StartLessonResponse,
  StartMistakePracticeResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { TrainerCalls } from "../model";

const PAGE_SETTINGS = "/api/page-settings";
/** What an open page must understand of every later version, whatever else that one says. */
const AnyStatus = zod.object({ version: zod.string() });

/** The calls to the program that serves the page. */
export const trainerCalls: TrainerCalls = {
  startTest: (seconds) =>
    outcomeOf({ method: "POST", path: "/api/timed-tests", body: { seconds }, answer: StartTimedTestResponse }),
  startSteps: (seconds, wish) =>
    outcomeOf({
      method: "POST",
      path: "/api/mistake-practice",
      body: { seconds, ...wish },
      answer: StartMistakePracticeResponse,
    }),
  startLesson: (body) => outcomeOf({ method: "POST", path: "/api/lessons", body, answer: StartLessonResponse }),
  addLine: (test, have) =>
    outcomeOf({ method: "POST", path: `/api/tests/${test}/lines`, body: { have }, answer: AddLineResponse }),
  recordKeys: async (test, body, closing) => {
    const path = `/api/tests/${test}/keys`;
    const outcome = await outcomeOf({ method: "POST", path, body, answer: RecordKeysResponse, keepalive: closing });
    return outcome.kind === "done" ? { kind: "done", value: undefined } : outcome;
  },
  finishTest: (test, body) =>
    outcomeOf({ method: "POST", path: `/api/tests/${test}/finish`, body, answer: FinishTestResponse }),
  checkTrainer: async () => {
    const outcome = await outcomeOf({ method: "GET", path: "/api/status", answer: AnyStatus });
    return outcome.kind === "done" ? { kind: "done", value: outcome.value.version } : outcome;
  },
  loadPageSettings: () => outcomeOf({ method: "GET", path: PAGE_SETTINGS, answer: ShowPageSettingsResponse }),
  keepPageSettings: async (body) => {
    const outcome = await outcomeOf({ method: "PUT", path: PAGE_SETTINGS, body, answer: ChangePageSettingsResponse });
    return outcome.kind === "done" ? { kind: "done", value: undefined } : outcome;
  },
};
