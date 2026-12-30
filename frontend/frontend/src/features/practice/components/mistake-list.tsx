import type { SpotListResponse } from "../../../shared/api";
import { percentText } from "../../../shared/percent";

interface MistakeListProps {
  readonly mistakes: SpotListResponse;
}

/** The mistakes a practice trains, the worst first, or why there are none. */
export function MistakeList({ mistakes: { state, spots } }: MistakeListProps) {
  if (spots.length === 0) {
    return (
      <p role="status" className="text-text-muted">
        {state === "too_few"
          ? "Too few samples here yet. Practise at random first, then your mistakes appear."
          : "No weak spots here now."}
      </p>
    );
  }
  return (
    <ul aria-label="Mistakes" className="flex flex-wrap gap-2">
      {spots.map(({ name, right }) => (
        <li key={name} className="min-w-31.5 rounded-tile border border-border bg-surface px-3 py-2 text-center">
          <p className="font-code text-tile">{name}</p>
          <p className="text-small text-danger">{percentText(right)}</p>
        </li>
      ))}
    </ul>
  );
}
