import { type MistakePracticeResponse, ShowMistakePracticeResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** The worst mistakes of the user, of every kind and together. */
export function loadMistakes(): Promise<CallOutcome<MistakePracticeResponse>> {
  return outcomeOf({ method: "GET", path: "/api/mistake-practice", answer: ShowMistakePracticeResponse });
}
