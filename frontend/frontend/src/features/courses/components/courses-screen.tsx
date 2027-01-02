import type { LessonCourseResponse } from "../../../shared/api";
import { chooseCourse, type CourseChoice, type LessonChoice, lessonChoice, toggleLesson } from "../model";
import { CourseCards } from "./course-cards";
import { LessonPart } from "./lesson-part";
import { LessonStart } from "./lesson-start";

interface CoursesScreenProps {
  readonly choice: CourseChoice;
  /** Every course; nothing until the trainer told them. */
  readonly courses: readonly LessonCourseResponse[] | undefined;
  readonly onChange: (choice: CourseChoice) => void;
  readonly onStart: (lesson: LessonChoice) => void;
}

/** The courses on top, the lessons of the open one below. */
export function CoursesScreen({ choice, courses = [], onChange, onStart }: CoursesScreenProps) {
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
