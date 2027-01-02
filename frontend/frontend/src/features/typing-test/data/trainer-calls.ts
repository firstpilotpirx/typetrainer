import {
  AddLineResponse,
  ChangePageSettingsResponse,
  RecordKeysResponse,
  ShowPageSettingsResponse,
  ShowVersionResponse,
  FinishTestResponse,
  StartLessonResponse,
  StartMistakePracticeResponse,
  StartTimedTestResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { TrainerCalls } from "../model";

const PAGE_SETTINGS = "/api/page-settings";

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
    const outcome = await outcomeOf({ method: "GET", path: "/api/version", answer: ShowVersionResponse });
    return outcome.kind === "done" ? { kind: "done", value: outcome.value.version } : outcome;
  },
  loadPageSettings: async () => {
    const outcome = await outcomeOf({ method: "GET", path: PAGE_SETTINGS, answer: ShowPageSettingsResponse });
    if (outcome.kind !== "done") return outcome;
    const { keyboard_shape: keyboard, letter_layout: layout, ...kept } = outcome.value;
    return { kind: "done", value: { ...kept, keyboard: keyboard ?? kept.keyboard, layout: layout ?? kept.layout } };
  },
  keepPageSettings: async (body) => {
    const outcome = await outcomeOf({ method: "PUT", path: PAGE_SETTINGS, body, answer: ChangePageSettingsResponse });
    return outcome.kind === "done" ? { kind: "done", value: undefined } : outcome;
  },
};
