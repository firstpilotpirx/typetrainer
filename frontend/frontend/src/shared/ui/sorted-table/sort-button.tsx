import type { Sort } from "./sort-rows";

const ICON = 14;
const UP = ["M3 8l4-4 4 4", "M7 4v16"];
const DOWN = ["M21 16l-4 4-4-4", "M17 20V4"];

interface SortButtonProps {
  /** The name of the column. */
  readonly name: string;
  readonly sort: Sort | undefined;
  /** The order of the rows is the one they came in. */
  readonly isFirst: boolean;
  readonly onSort: () => void;
}

/** The head of a column; both arrows show that it can be sorted, one that the user sorted by it. */
export function SortButton({ name, sort, isFirst, onSort }: SortButtonProps) {
  const isReversed = sort?.isReversed;
  const isSorted = sort?.by === name;
  const isChosen = isSorted && !isFirst;
  const order = isReversed ? "descending" : "ascending";
  const arrow = isReversed ? DOWN : UP;
  return (
    <th scope="col" aria-sort={isSorted ? order : undefined} className="px-3 py-2 font-medium">
      <button type="button" className="flex cursor-pointer items-center gap-1" onClick={onSort}>
        {name}
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          width={ICON}
          height={ICON}
          fill="none"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          className={isChosen ? "stroke-accent" : "stroke-text-muted"}
        >
          {(isChosen ? arrow : [...UP, ...DOWN]).map((line) => (
            <path key={line} d={line} />
          ))}
        </svg>
      </button>
    </th>
  );
}
