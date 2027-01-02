import { type LessonListResponse, ShowLessonsResponse } from "../../../shared/api";
import { outcomeOf } from "../../../shared/api/client";
import type { CallOutcome } from "../../../shared/call-outcome";

/** Every course with its lessons and how far the user came. */
export function loadCourses(): Promise<CallOutcome<LessonListResponse>> {
  return outcomeOf({ method: "GET", path: "/api/lessons", answer: ShowLessonsResponse });
}
