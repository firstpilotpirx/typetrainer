import type { LessonResponse, PracticeKindRequest } from "../../../shared/api";

/** What the user chose on the screen of the courses. */
export interface CourseChoice {
  /** The open course. */
  readonly what: PracticeKindRequest;
  /** The switch for capital letters; it stays as it is while numbers and symbols are open. */
  readonly capitals: boolean;
  /** The lessons to type together in the order picked; nothing while a click starts a lesson. */
  readonly picked: readonly string[] | undefined;
}

/** A lesson of single items, or of the mix of a group by its id. */
export type LessonChoice = { readonly what: PracticeKindRequest } & (
  { readonly items: readonly string[] } | { readonly mix: string }
);

export const FIRST_COURSE: CourseChoice = { what: "letters", capitals: false, picked: undefined };

/** Opens another course. Words have only mixes, and a mix is typed alone. */
export function chooseCourse(choice: CourseChoice, what: PracticeKindRequest): CourseChoice {
  return { ...choice, what, picked: choice.picked && what !== "words" ? [] : undefined };
}

export function pickSeveral(choice: CourseChoice, isOn: boolean): CourseChoice {
  return { ...choice, picked: isOn ? [] : undefined };
}

/** Picks a lesson, or takes it out again. */
export function toggleLesson(choice: CourseChoice, name: string): CourseChoice {
  const { picked = [] } = choice;
  return { ...choice, picked: picked.includes(name) ? picked.filter((held) => held !== name) : [...picked, name] };
}

/** The choice when a lesson of this course has started. */
export function afterStart(choice: CourseChoice, what: PracticeKindRequest): CourseChoice {
  return { ...choice, what, picked: undefined };
}

export function lessonChoice(what: PracticeKindRequest, { name, mix }: LessonResponse): LessonChoice {
  return mix ? { what, mix: name } : { what, items: [name] };
}

/** Whether a word of this course can begin with a capital letter. */
export function hasCapitals(what: PracticeKindRequest): boolean {
  return what !== "numbers" && what !== "symbols";
}

/** The lesson as the trainer takes it. */
export function withCapitals({ capitals }: CourseChoice, lesson: LessonChoice) {
  return { ...lesson, capitals: capitals && hasCapitals(lesson.what) };
}
