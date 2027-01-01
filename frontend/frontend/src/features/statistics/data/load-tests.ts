import { type PeriodRequest, ShowTestsResponse, type StatisticsKindRequest } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { CountedTests } from "../model";

/** The finished tests of a period, or the practices. */
export async function loadTests(period: PeriodRequest, of: StatisticsKindRequest): Promise<CallOutcome<CountedTests>> {
  const path = `/api/statistics/tests?period=${period}&of=${of}`;
  const outcome = await outcomeOf({ method: "GET", path, answer: ShowTestsResponse });
  return outcome.kind === "done" ? { kind: "done", value: { of, tests: outcome.value } } : outcome;
}
