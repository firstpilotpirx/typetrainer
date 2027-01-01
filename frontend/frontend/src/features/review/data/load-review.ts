import { ShowTestReviewResponse, type TestReviewResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** What was typed in the finished test with that id. */
export function loadReview(test: string): Promise<CallOutcome<TestReviewResponse>> {
  return outcomeOf({ method: "GET", path: `/api/tests/${test}/review`, answer: ShowTestReviewResponse });
}
