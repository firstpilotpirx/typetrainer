import { useState } from "react";
import { useAnswer } from "../../../shared/answer";
import { loadCourses } from "../data";
import { type CourseChoice, FIRST_COURSE } from "../model";

/** The choice of a lesson, `first` at the beginning and kept while the page is open; how far the user came is asked for each time the courses open. */
export function useCourses(isOpen: boolean, first?: Partial<CourseChoice>) {
  const [choice, setChoice] = useState<CourseChoice>({ ...FIRST_COURSE, ...first });
  const { value, ...trainer } = useAnswer(isOpen, loadCourses);
  return { choice, setChoice, courses: value?.courses, ...trainer };
}
