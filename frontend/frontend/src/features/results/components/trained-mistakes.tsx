import type { TrainedMistakeResponse } from "../../../shared/api";
import { percentText } from "../../../shared/percent";
import { STEP_NAMES } from "../../../shared/step-name";

function TrainedMistake({
  name,
  first_right: first,
  last_right: last,
  step,
  passed,
}: Readonly<TrainedMistakeResponse>) {
  return (
    <li className="rounded-card border border-border bg-surface px-5 py-4">
      <p className="flex flex-wrap items-center justify-between gap-x-3">
        <span className="font-code text-spot font-semibold">{name}</span>
        <span className={`font-medium ${passed ? "text-success" : "text-text-muted"}`}>
          {passed ? "Passed" : `Stopped at ${STEP_NAMES.get(step) ?? step}`}
        </span>
      </p>
      <p className="mt-2 font-code text-tile tabular-nums">
        <span className="text-text-muted">{`${percentText(first)} → `}</span>
        {percentText(last)}
      </p>
    </li>
  );
}

/** As wide as its picture, and narrower where a lesson does not fit. */
const LESSON_COLUMNS = { gridTemplateColumns: "repeat(auto-fill, minmax(min(20rem, 100%), 20rem))" };

interface TrainedMistakesProps {
  readonly trained: readonly TrainedMistakeResponse[];
  readonly isLesson: boolean;
}

/** How far every mistake came in practice by steps, or every item of a lesson. */
export function TrainedMistakes({ trained, isLesson }: TrainedMistakesProps) {
  const title = isLesson ? "Lesson" : "Trained mistakes";
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-tile font-semibold">{title}</h2>
      {trained.length === 0 ? (
        <p className="text-text-muted">No line was finished.</p>
      ) : (
        <>
          <ul
            aria-label={title}
            className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
            style={isLesson ? LESSON_COLUMNS : undefined}
          >
            {trained.map((mistake) => (
              <TrainedMistake key={`${mistake.what} ${mistake.name}`} {...mistake} />
            ))}
          </ul>
          {!isLesson && (
            <p className="text-small text-text-muted">
              From the first line to the last one. A mistake leaves the list when it stays right in the next days.
            </p>
          )}
        </>
      )}
    </section>
  );
}
