import { type ReactNode, useState } from "react";
import type { SpotRowResponse, SpotTableResponse } from "../../../shared/api";
import { Button } from "../../../shared/ui/button";
import { ACCURACY_FIRST, isWeak, moreText, nextSort, type PickedSpot, rowCount, type Sort, sortRows } from "../model";
import { SortButton } from "./sort-button";

interface RowsProps {
  readonly what: PickedSpot["what"];
  readonly rows: readonly SpotRowResponse[];
  readonly picked: PickedSpot | undefined;
  readonly onPick: (spot: PickedSpot) => void;
}

const CELL = "px-3 py-2";

function Rows({ what, rows, picked, onPick }: RowsProps) {
  return rows.map((row) => {
    const { name, right, speed } = row;
    const isPicked = picked?.what === what && picked.name === name;
    return (
      <tr key={name} className="border-t border-border tabular-nums">
        <td className={CELL}>
          <button
            type="button"
            aria-pressed={isPicked}
            className={`block cursor-pointer font-code text-tile font-semibold hover:text-accent ${isPicked ? "text-accent" : ""}`}
            onClick={() => {
              onPick({ what, name });
            }}
          >
            {name}
          </button>
        </td>
        <td className={`${CELL} ${isWeak(row) ? "text-danger" : ""}`}>{Math.round(right)} %</td>
        <td className={CELL}>{speed === undefined ? "–" : `${String(Math.round(speed))} wpm`}</td>
      </tr>
    );
  });
}

interface SpotTableProps extends Omit<RowsProps, "rows"> {
  readonly title: string;
  /** The name of the first column. */
  readonly column: string;
  readonly table: SpotTableResponse;
  /** A choice beside the title. */
  readonly children?: ReactNode;
}

interface SortedRowsProps extends Omit<SpotTableProps, "children"> {
  readonly rowCount: number;
}

/** The rows in the order of the clicked column. */
function SortedRows({ title, column, table, rowCount: most, ...picking }: SortedRowsProps) {
  const [sort, setSort] = useState<Sort>(ACCURACY_FIRST);
  const columns = [
    ["name", column],
    ["right", "Accuracy"],
    ["speed", "Speed"],
  ] as const;
  return (
    <div className="overflow-x-auto rounded-table border border-border">
      <table aria-label={title} className="w-full">
        <thead className="bg-background">
          <tr className="text-text-muted">
            {columns.map(([by, label]) => (
              <SortButton
                key={by}
                by={by}
                label={label}
                sort={sort}
                onSort={() => {
                  setSort(nextSort(sort, by));
                }}
              />
            ))}
          </tr>
        </thead>
        <tbody>
          <Rows rows={sortRows(table.rows, sort).slice(0, most)} {...picking} />
        </tbody>
      </table>
    </div>
  );
}

/** The letters, combinations or words with enough samples. */
export function SpotTable({ children, ...shown }: SpotTableProps) {
  const [isAll, setIsAll] = useState(false);
  const { title, table } = shown;
  const more = moreText(table.count, isAll);
  return (
    <section aria-label={title} className="flex flex-col gap-3">
      <div className="flex h-9 items-center justify-between">
        <h2 className="text-tile font-semibold">{title}</h2>
        {children}
      </div>
      {table.count === 0 ? <p>Too few samples yet.</p> : <SortedRows {...shown} rowCount={rowCount(isAll)} />}
      {more !== undefined && (
        <Button
          look="small"
          onClick={() => {
            setIsAll(!isAll);
          }}
        >
          {more}
        </Button>
      )}
    </section>
  );
}
