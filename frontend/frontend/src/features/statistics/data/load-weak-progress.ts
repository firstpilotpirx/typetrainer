import {
  type PeriodRequest,
  ShowWeakProgressResponse,
  ShowWeakSpotProgressResponse,
  type WeakProgressResponse,
} from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { PickedSpot, WeakLine } from "../model";

interface WeakSpots {
  readonly period: PeriodRequest;
  readonly kinds: WeakProgressResponse;
}

/** The weak letters, combinations and words of a period. */
export async function loadWeakProgress(period: PeriodRequest): Promise<CallOutcome<WeakSpots>> {
  const path = `/api/statistics/weak?period=${period}`;
  const outcome = await outcomeOf({ method: "GET", path, answer: ShowWeakProgressResponse });
  return outcome.kind === "done" ? { kind: "done", value: { period, kinds: outcome.value } } : outcome;
}

/** How one of them went over a period. */
export async function loadWeakLine(period: PeriodRequest, spot: PickedSpot): Promise<CallOutcome<WeakLine>> {
  const path = `/api/statistics/weak/spot?period=${period}&what=${spot.what}&name=${encodeURIComponent(spot.name)}`;
  const outcome = await outcomeOf({ method: "GET", path, answer: ShowWeakSpotProgressResponse });
  return outcome.kind === "done" ? { kind: "done", value: { period, spot, points: outcome.value.points } } : outcome;
}
