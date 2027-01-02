import { type LayoutRequest, type LessonListResponse, ShowLessonsResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** Every course with its lessons and how far the user came; the letters stand by the rows of the layout. */
export function loadCourses(layout: LayoutRequest): Promise<CallOutcome<LessonListResponse>> {
  return outcomeOf({ method: "GET", path: `/api/lessons?layout=${layout}`, answer: ShowLessonsResponse });
}
