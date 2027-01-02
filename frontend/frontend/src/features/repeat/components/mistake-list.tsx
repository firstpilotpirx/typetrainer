import type { MistakeListResponse } from "../../../shared/api";
import { KINDS } from "../../../shared/kind-name";
import { percentText } from "../../../shared/percent";

interface MistakeListProps {
  readonly list: MistakeListResponse;
}

/** The mistakes a practice trains by their kinds, or why there are none. */
export function MistakeList({ list: { state, mistakes } }: MistakeListProps) {
  if (mistakes.length === 0) {
    return (
      <p role="status" className="text-text-muted">
        {state === "too_few"
          ? "Too few samples yet. Start with a lesson or a test, then your mistakes appear."
          : "No weak spots now."}
      </p>
    );
  }
  const kinds = KINDS.filter(([kind]) => mistakes.some(({ what }) => what === kind));
  return (
    <div className="flex flex-wrap gap-8 py-2">
      {kinds.map(([kind, title]) => (
        <div key={kind} className="flex flex-col gap-2">
          <p className="text-small text-text-muted">{title}</p>
          <ul aria-label={title} className="flex flex-wrap gap-2">
            {mistakes
              .filter(({ what }) => what === kind)
              .map(({ name, right }) => (
                <li key={name} className="rounded-tile border border-border bg-surface px-4 py-2 text-center">
                  <p className="font-code text-tile">{name}</p>
                  <p className="text-small text-danger">{percentText(right)}</p>
                </li>
              ))}
          </ul>
        </div>
      ))}
    </div>
  );
}
