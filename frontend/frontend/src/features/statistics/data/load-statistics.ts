import { ShowSpotStatisticsResponse, ShowStatisticsResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { Counted, Question } from "../model";

/** The statistics of a period and, for a picked spot, its own numbers beside them. */
export async function loadStatistics(question: Question): Promise<CallOutcome<Counted>> {
  const { period, of, spot } = question;
  const asked = `period=${period}&of=${of}`;
  const [statistics, ofSpot] = await Promise.all([
    outcomeOf({ method: "GET", path: `/api/statistics?${asked}`, answer: ShowStatisticsResponse }),
    spot &&
      outcomeOf({
        method: "GET",
        path: `/api/statistics/spot?${asked}&what=${spot.what}&name=${encodeURIComponent(spot.name)}`,
        answer: ShowSpotStatisticsResponse,
      }),
  ]);
  if (statistics.kind !== "done") return statistics;
  const progress = ofSpot ?? statistics;
  if (progress.kind !== "done") return progress;
  return { kind: "done", value: { question, statistics: statistics.value, progress: progress.value } };
}
