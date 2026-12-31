import {
  type MistakePracticeResponse,
  type PracticeResponse,
  ShowMistakePracticeResponse,
  ShowPracticeResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** Everything the user can train. */
export function loadPractice(): Promise<CallOutcome<PracticeResponse>> {
  return outcomeOf({ method: "GET", path: "/api/practice", answer: ShowPracticeResponse });
}

/** The worst mistakes of the user, of every kind and together. */
export function loadMistakes(): Promise<CallOutcome<MistakePracticeResponse>> {
  return outcomeOf({ method: "GET", path: "/api/mistake-practice", answer: ShowMistakePracticeResponse });
}
