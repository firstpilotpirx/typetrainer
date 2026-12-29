import type { PracticeRequest, SpotListResponse, WeakSpotResponse } from "../../../shared/api";
import { barWidth, practiceOf, spotText } from "../model";
import type { TestScope } from "./use-weak-spots";

export type OnPractise = (practice: PracticeRequest) => void;

interface SpotButtonProps {
  readonly spot: WeakSpotResponse;
  readonly onPractise: OnPractise;
}

/** One weak spot; a click practises it alone. */
function SpotButton({ spot, onPractise }: SpotButtonProps) {
  return (
    <button
      type="button"
      aria-label={`Practise ${spot.name}`}
      className="flex w-full cursor-pointer flex-col gap-1.5 rounded-tile px-3 py-2 hover:bg-surface-hover"
      onClick={() => {
        const practice = practiceOf([spot]);
        if (practice !== undefined) onPractise(practice);
      }}
    >
      <span className="flex flex-wrap items-baseline justify-between gap-x-3">
        <span className="truncate font-code text-spot font-semibold">{spot.name}</span>
        <span className="text-small text-text-muted">{spotText(spot)}</span>
      </span>
      <span className="flex h-1 rounded-pill bg-border">
        <span className="rounded-pill bg-danger" style={{ width: barWidth(spot.right) }} />
      </span>
    </button>
  );
}

function emptyText({ state }: SpotListResponse, scope: TestScope): string {
  if (state === "too_few") return "Too few samples yet. Type more tests.";
  return scope === "all" ? "No weak spots." : "No mistakes.";
}

interface SpotCardProps {
  readonly title: string;
  readonly list: SpotListResponse;
  readonly scope: TestScope;
  readonly onPractise: OnPractise;
}

/** The weak spots of one kind. */
export function SpotCard({ title, list, scope, onPractise }: SpotCardProps) {
  return (
    <div
      role="group"
      aria-label={title}
      className="flex flex-col gap-2 rounded-card border border-border bg-surface p-3"
    >
      <p className="px-3 text-text-muted">{title}</p>
      {list.spots.length === 0 && <p className="px-3 py-2">{emptyText(list, scope)}</p>}
      <div>
        {list.spots.map((spot) => (
          <SpotButton key={`${spot.what} ${spot.name}`} spot={spot} onPractise={onPractise} />
        ))}
      </div>
    </div>
  );
}
