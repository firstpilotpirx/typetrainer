import type { LessonResponse, PracticeKindRequest } from "../../../shared/api";
import { STEP_NAMES } from "../../../shared/step-name";
import type { LessonChoice } from "./course-choice";

const wordsOf = (id: string) => id.replaceAll("-", " ");

/** The mix of a whole course. */
const allOf = (what: PracticeKindRequest) => `all ${what === "numbers" ? "digits" : what}`;

export function partTitle(what: PracticeKindRequest, part: string): string {
  if (what === "combinations") return `${part} letters`;
  if (what === "numbers") return "Digits";
  const words = wordsOf(part);
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** What the tile of a lesson shows under the title of its part. */
export function lessonLabel(what: PracticeKindRequest, part: string, { name, mix }: LessonResponse): string {
  if (!mix) return name;
  if (name === part) return "mix";
  return name === "all" ? allOf(what) : wordsOf(name);
}

function mixName(what: PracticeKindRequest, mix: string): string {
  if (mix === "all") return allOf(what);
  if (what === "words") return `${mix} words`;
  return what === "combinations" ? `${mix} letters mix` : `${wordsOf(mix)} mix`;
}

/** The name of a lesson where no part tells more. */
export function lessonName(what: PracticeKindRequest, { name, mix }: LessonResponse): string {
  return mix ? mixName(what, name) : name;
}

/** What is typed in a lesson, in a few words. */
export function wishName(lesson: LessonChoice): string {
  return "mix" in lesson ? mixName(lesson.what, lesson.mix) : lesson.items.join(" ");
}

/** How far the user came in a lesson. */
export function stateText({ state, step }: LessonResponse): string {
  if (state === "passed") return "✓ passed";
  if (state !== "begun") return state;
  const steps = [...STEP_NAMES.keys()];
  return `step ${String(steps.findIndex((name) => name === step) + 1)}/${String(steps.length)}`;
}
