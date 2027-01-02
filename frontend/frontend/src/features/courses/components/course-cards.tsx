import type { LessonCourseResponse, PracticeKindRequest } from "../../../shared/api";
import { KINDS } from "../../../shared/kind-name";

const NAMES = new Map(KINDS);
const PERCENT = 100;
/** Five in a row on a wide screen, fewer on a narrow one. */
const COLUMNS = { gridTemplateColumns: "repeat(auto-fill, minmax(9rem, 1fr))" };

interface CourseCardProps {
  readonly course: LessonCourseResponse;
  readonly isOpen: boolean;
  readonly onOpen: (what: PracticeKindRequest) => void;
}

function CourseCard({ course: { what, passed, total }, isOpen, onOpen }: CourseCardProps) {
  const name = NAMES.get(what) ?? what;
  const count = `${String(passed)} of ${String(total)} passed`;
  return (
    <button
      type="button"
      aria-label={`${name}, ${count}`}
      aria-pressed={isOpen}
      className={`flex cursor-pointer flex-col items-start rounded-card border px-4 py-3 ${isOpen ? "border-accent bg-accent-soft" : "border-border bg-surface hover:bg-surface-hover"}`}
      onClick={() => {
        onOpen(what);
      }}
    >
      <span className="font-medium">{name}</span>
      <span className="mt-1 text-text-muted">{count}</span>
      <span className="mt-2 flex h-1 w-full bg-border">
        <span className="bg-success" style={{ width: `${String((passed / total) * PERCENT)}%` }} />
      </span>
    </button>
  );
}

interface CourseCardsProps {
  readonly courses: readonly LessonCourseResponse[];
  readonly open: PracticeKindRequest;
  readonly onOpen: (what: PracticeKindRequest) => void;
}

/** Every course with the share of its lessons that passed. */
export function CourseCards({ courses, open, onOpen }: CourseCardsProps) {
  return (
    <div role="group" aria-label="Courses" className="grid gap-3" style={COLUMNS}>
      {courses.map((course) => (
        <CourseCard key={course.what} course={course} isOpen={course.what === open} onOpen={onOpen} />
      ))}
    </div>
  );
}
