import type { LessonPartResponse, LessonResponse, PracticeKindRequest } from "../../../shared/api";
import { lessonLabel, lessonName, partTitle, stateText } from "../model";

/** On a wide screen eleven letters stand in a row, or seven longer names; fewer on a narrow one. */
const LETTER_COLUMNS = { gridTemplateColumns: "repeat(auto-fill, minmax(4rem, 1fr))" };
const COLUMNS = { gridTemplateColumns: "repeat(auto-fill, minmax(6.5rem, 1fr))" };
/** The longest name that fits one column, such as "medium". */
const SHORT_NAME = 6;
const WIDE = { gridColumn: "span 2" };

const TONES: Readonly<Record<LessonResponse["state"], string>> = {
  passed: "text-success",
  repeat: "text-danger",
  new: "text-text-muted",
  begun: "text-text-muted",
};

interface LessonPartProps {
  readonly what: PracticeKindRequest;
  readonly part: LessonPartResponse;
  /** The picked lessons; nothing while a click starts one. */
  readonly picked: readonly string[] | undefined;
  readonly onPick: (lesson: LessonResponse) => void;
}

interface LessonTileProps extends Omit<LessonPartProps, "part"> {
  readonly lesson: LessonResponse;
  /** The name under the title of the part. */
  readonly label: string;
}

/** One lesson and how far the user came in it. A mix is typed alone, so it cannot be picked. */
function LessonTile({ what, lesson, label, picked, onPick }: LessonTileProps) {
  const isPicked = !lesson.mix && picked?.includes(lesson.name) === true;
  const state = stateText(lesson);
  return (
    <button
      type="button"
      aria-label={`${lessonName(what, lesson)}, ${state}`}
      aria-pressed={picked === undefined ? undefined : isPicked}
      disabled={picked !== undefined && lesson.mix}
      className={`flex cursor-pointer flex-col items-center rounded-tile border px-1 py-2 disabled:cursor-default ${isPicked ? "border-accent bg-accent-soft" : "border-border bg-surface hover:bg-surface-hover"}`}
      style={label.length > SHORT_NAME ? WIDE : undefined}
      onClick={() => {
        onPick(lesson);
      }}
    >
      <span className="font-code text-tile">{label}</span>
      <span className={`text-small ${TONES[lesson.state]}`}>{state}</span>
    </button>
  );
}

/** The lessons of one part of a course. */
export function LessonPart({ what, part: { id, lessons }, picked, onPick }: LessonPartProps) {
  const title = partTitle(what, id);
  return (
    <div role="group" aria-label={title} className="flex flex-col gap-2">
      <p className="text-small text-text-muted">{title}</p>
      <div className="grid gap-2" style={what === "letters" ? LETTER_COLUMNS : COLUMNS}>
        {lessons.map((lesson) => (
          <LessonTile
            key={`${lesson.name} ${String(lesson.mix)}`}
            what={what}
            lesson={lesson}
            label={lessonLabel(what, id, lesson)}
            picked={picked}
            onPick={onPick}
          />
        ))}
      </div>
    </div>
  );
}
