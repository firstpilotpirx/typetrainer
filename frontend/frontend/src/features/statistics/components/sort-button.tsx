import { ACCURACY_FIRST, type Sort } from "../model";

const ICON = 14;
const UP = ["M3 8l4-4 4 4", "M7 4v16"];
const DOWN = ["M21 16l-4 4-4-4", "M17 20V4"];

interface SortButtonProps {
  readonly by: Sort["by"];
  readonly label: string;
  readonly sort: Sort;
  readonly onSort: () => void;
}

/** The head of a column; both arrows show that it can be sorted, one that the user sorted by it. */
export function SortButton({ by, label, sort, onSort }: SortButtonProps) {
  const { isReversed } = sort;
  const isSorted = sort.by === by;
  const isChosen = isSorted && (isReversed || by !== ACCURACY_FIRST.by);
  const order = isReversed ? "descending" : "ascending";
  const arrow = isReversed ? DOWN : UP;
  return (
    <th scope="col" aria-sort={isSorted ? order : undefined} className="px-3 py-2 font-medium">
      <button type="button" className="flex cursor-pointer items-center gap-1" onClick={onSort}>
        {label}
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          width={ICON}
          height={ICON}
          strokeLinecap="round"
          strokeLinejoin="round"
          className={`fill-none stroke-2 ${isChosen ? "stroke-accent" : "stroke-text-muted"}`}
        >
          {(isChosen ? arrow : [...UP, ...DOWN]).map((line) => (
            <path key={line} d={line} />
          ))}
        </svg>
      </button>
    </th>
  );
}
