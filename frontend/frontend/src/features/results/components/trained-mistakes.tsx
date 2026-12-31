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

const TITLE = "Trained mistakes";

/** How far every mistake came in practice by steps. */
export function TrainedMistakes({ trained }: { readonly trained: readonly TrainedMistakeResponse[] }) {
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-tile font-semibold">{TITLE}</h2>
      {trained.length === 0 ? (
        <p className="text-text-muted">No line was finished.</p>
      ) : (
        <>
          <ul aria-label={TITLE} className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {trained.map((mistake) => (
              <TrainedMistake key={`${mistake.what} ${mistake.name}`} {...mistake} />
            ))}
          </ul>
          <p className="text-small text-text-muted">
            From the first line to the last one. A mistake leaves the list when it stays right in the next days.
          </p>
        </>
      )}
    </section>
  );
}
