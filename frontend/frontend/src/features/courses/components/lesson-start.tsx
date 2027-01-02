import type { LessonCourseResponse } from "../../../shared/api";
import { Button } from "../../../shared/ui/button";
import { Switch } from "../../../shared/ui/switch";
import { type CourseChoice, hasCapitals, type LessonChoice, lessonChoice, lessonName, pickSeveral } from "../model";

interface LessonStartProps {
  readonly choice: CourseChoice;
  readonly course: LessonCourseResponse;
  readonly onChange: (choice: CourseChoice) => void;
  readonly onStart: (lesson: LessonChoice) => void;
}

/** The start of the picked lessons, or of the next one of the course. */
function StartButton({ choice: { picked }, course: { what, next }, onStart }: Omit<LessonStartProps, "onChange">) {
  if (picked !== undefined) {
    return (
      <>
        <Button
          look="main"
          disabled={picked.length === 0}
          onClick={() => {
            onStart({ what, items: picked });
          }}
        >
          {`Start ${String(picked.length)} ${picked.length === 1 ? "lesson" : "lessons"}`}
        </Button>
        <p className="text-text-muted">They take turns, line by line</p>
      </>
    );
  }
  if (next === undefined) return <p className="text-text-muted">Click any lesson</p>;
  return (
    <>
      <Button
        look="main"
        onClick={() => {
          onStart(lessonChoice(what, next));
        }}
      >
        {`Continue: ${lessonName(what, next)}`}
      </Button>
      <p className="text-text-muted">or click any lesson</p>
    </>
  );
}

/** How the next lesson starts and what it is like. */
export function LessonStart({ choice, course, onChange, onStart }: LessonStartProps) {
  const hasSingle = course.parts.some(({ lessons }) => lessons.some(({ mix }) => !mix));
  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex flex-wrap items-center gap-4">
        <StartButton choice={choice} course={course} onStart={onStart} />
      </div>
      <div className="flex flex-wrap items-center gap-x-5">
        {hasSingle && (
          <Switch
            label="Pick several"
            isOn={choice.picked !== undefined}
            onChange={({ currentTarget }) => {
              onChange(pickSeveral(choice, currentTarget.checked));
            }}
          />
        )}
        {hasCapitals(course.what) && (
          <Switch
            label="Capitals"
            isOn={choice.capitals}
            onChange={({ currentTarget }) => {
              onChange({ ...choice, capitals: currentTarget.checked });
            }}
          />
        )}
      </div>
    </div>
  );
}
