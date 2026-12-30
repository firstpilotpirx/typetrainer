import { ShowWeakSpotsResponse, type WeakSpotReportResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** The weak spots over all tests, or those of the given test only. */
export function loadWeakSpots(test?: string): Promise<CallOutcome<WeakSpotReportResponse>> {
  const path = test === undefined ? "/api/weak-spots" : `/api/tests/${test}/weak-spots`;
  return outcomeOf({ method: "GET", path, answer: ShowWeakSpotsResponse });
}
