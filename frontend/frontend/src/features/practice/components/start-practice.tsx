import type { PracticeGroupResponse } from "../../../shared/api";

interface StartPracticeProps {
  /** The chosen group; nothing until the groups are known. */
  readonly group: PracticeGroupResponse | undefined;
  /** Single items of the group are chosen. */
  readonly hasChosen: boolean;
  readonly onStart: () => void;
}

function hintOf({ items, available }: PracticeGroupResponse, hasChosen: boolean): string {
  if (!available) return "The word list has no such word";
  if (hasChosen) return "Only the chosen ones";
  return items.length > 0 ? "Random from this group; click to choose only some" : "Random from this group";
}

/** The start of the practice, and what its text is made of. */
export function StartPractice({ group, hasChosen, onStart }: StartPracticeProps) {
  return (
    <div className="flex flex-wrap items-baseline gap-3">
      <button
        type="button"
        disabled={group?.available !== true}
        className="cursor-pointer rounded-pill bg-accent px-5 py-1.75 text-button font-medium text-on-accent disabled:cursor-default disabled:opacity-40"
        onClick={onStart}
      >
        Start
      </button>
      <p role="status" className="text-text-muted">
        {group === undefined ? "" : hintOf(group, hasChosen)}
      </p>
    </div>
  );
}
