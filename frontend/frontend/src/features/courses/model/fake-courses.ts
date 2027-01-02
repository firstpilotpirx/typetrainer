import type { LessonCourseResponse, LessonListResponse, LessonResponse } from "../../../shared/api";

export const lesson = (name: string, more: Partial<LessonResponse> = {}): LessonResponse => ({
  name,
  mix: false,
  state: "new",
  ...more,
});
const mix = (name: string) => lesson(name, { mix: true });

const course = (
  what: LessonCourseResponse["what"],
  passed: number,
  parts: LessonCourseResponse["parts"],
): LessonCourseResponse => ({ what, passed, total: parts.flatMap(({ lessons }) => lessons).length, parts });

/** The courses of a user who passed two letters, one of which goes wrong again, and began a third one. */
export const COURSES: LessonListResponse = {
  courses: [
    {
      ...course("letters", 2, [
        {
          id: "home-row",
          lessons: [
            lesson("f", { state: "passed" }),
            lesson("d", { state: "repeat" }),
            lesson("a", { state: "begun", step: "words" }),
            mix("home-row"),
          ],
        },
        { id: "bottom-row", lessons: [lesson("z"), lesson("b"), mix("bottom-row")] },
        { id: "together", lessons: [mix("left-hand"), mix("all")] },
      ]),
      next: lesson("a", { state: "begun", step: "words" }),
    },
    {
      ...course("combinations", 0, [{ id: "2", lessons: [lesson("th"), lesson("er"), mix("2")] }]),
      next: lesson("th"),
    },
    { ...course("words", 0, [{ id: "words", lessons: [mix("short"), mix("medium")] }]), next: mix("short") },
    { ...course("numbers", 0, [{ id: "numbers", lessons: [lesson("7"), mix("right-hand"), mix("all")] }]) },
    { ...course("symbols", 0, [{ id: "signs", lessons: [lesson("#"), mix("signs")] }]), next: lesson("#") },
  ],
};
