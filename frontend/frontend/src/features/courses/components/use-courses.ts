import { useState } from "react";
import { useAnswer } from "../../../shared/answer";
import { loadCourses } from "../data";
import { FIRST_COURSE } from "../model";

/** The choice of a lesson, kept while the page is open; how far the user came is asked for each time the courses open. */
export function useCourses(isOpen: boolean) {
  const [choice, setChoice] = useState(FIRST_COURSE);
  const { value, ...trainer } = useAnswer(isOpen, loadCourses);
  return { choice, setChoice, courses: value?.courses, ...trainer };
}
