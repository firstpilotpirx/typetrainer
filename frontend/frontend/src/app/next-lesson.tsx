import { lessonChoice, lessonName } from "../features/courses";
import { Button } from "../shared/ui/button";
import type { Learning } from "./use-page";

interface NextLessonProps {
  readonly learning: Learning;
}

/** Starts the next lesson of the course of the last one, if there is one. */
export function NextLesson({ learning: { courses, choice, onLearn } }: NextLessonProps) {
  const course = courses?.find(({ what }) => what === choice.what);
  const next = course?.next;
  if (next === undefined) return null;
  return (
    <Button
      look="main"
      onClick={() => {
        onLearn(lessonChoice(choice.what, next));
      }}
    >
      Next lesson: {lessonName(choice.what, next)}
    </Button>
  );
}
