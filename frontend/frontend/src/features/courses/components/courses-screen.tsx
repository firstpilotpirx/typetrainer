import type { LessonCourseResponse } from "../../../shared/api";
import { type KeyboardChoice, LayoutChoice } from "../../../shared/keyboard";
import { chooseCourse, type CourseChoice, type LessonChoice, lessonChoice, toggleLesson } from "../model";
import { CourseCards } from "./course-cards";
import { LessonPart } from "./lesson-part";
import { LessonStart } from "./lesson-start";

interface CoursesScreenProps {
  readonly choice: CourseChoice;
  /** Every course; nothing until the trainer told them. */
  readonly courses: readonly LessonCourseResponse[] | undefined;
  readonly keyboard: KeyboardChoice;
  readonly onChange: (choice: CourseChoice) => void;
  readonly onStart: (lesson: LessonChoice) => void;
}

/** The courses on top, for letters the layout that arranges them, and the lessons of the open one below. */
export function CoursesScreen({ choice, courses = [], keyboard, onChange, onStart }: CoursesScreenProps) {
  const { what, picked } = choice;
  const open = courses.find((course) => course.what === what);
  return (
    <div className="mx-auto flex max-w-199 flex-col gap-6 py-8">
      <CourseCards
        courses={courses}
        open={what}
        onOpen={(next) => {
          onChange(chooseCourse(choice, next));
        }}
      />
      {open?.what === "letters" && (
        <div className="flex flex-wrap items-center gap-3">
          <p className="text-text-muted">Layout</p>
          <LayoutChoice choice={keyboard} />
        </div>
      )}
      {open !== undefined && <LessonStart choice={choice} course={open} onChange={onChange} onStart={onStart} />}
      {open?.parts.map((part) => (
        <LessonPart
          key={part.id}
          what={what}
          part={part}
          picked={picked}
          onPick={(lesson) => {
            if (picked === undefined) onStart(lessonChoice(what, lesson));
            else onChange(toggleLesson(choice, lesson.name));
          }}
        />
      ))}
    </div>
  );
}
