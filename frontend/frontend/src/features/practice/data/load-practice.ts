import { type PracticeResponse, ShowPracticeResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** Everything the user can train. */
export function loadPractice(): Promise<CallOutcome<PracticeResponse>> {
  return outcomeOf({ method: "GET", path: "/api/practice", answer: ShowPracticeResponse });
}
