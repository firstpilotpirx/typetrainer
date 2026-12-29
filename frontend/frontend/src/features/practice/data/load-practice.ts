import {
  type MistakesResponse,
  type PracticeResponse,
  ShowMistakesResponse,
  ShowPracticeResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** Everything the user can train. */
export function loadPractice(): Promise<CallOutcome<PracticeResponse>> {
  return outcomeOf({ method: "GET", path: "/api/practice", answer: ShowPracticeResponse });
}

/** The worst mistakes of the user in every group. */
export function loadMistakes(): Promise<CallOutcome<MistakesResponse>> {
  return outcomeOf({ method: "GET", path: "/api/practice/mistakes", answer: ShowMistakesResponse });
}
