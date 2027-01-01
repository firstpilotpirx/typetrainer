import { type ReactNode, useState } from "react";
import type { SpotRowResponse, SpotTableResponse } from "../../../shared/api";
import { Button } from "../../../shared/ui/button";
import { type Column, SortedTable } from "../../../shared/ui/sorted-table";
import { isWeak, moreText, type PickedSpot, rowCount } from "../model";
import { SpotButton } from "./spot-button";

const ACCURACY = "Accuracy";
/** The order the trainer gives. */
const WORST_FIRST = { by: ACCURACY, isReversed: false };

interface SpotTableProps {
  readonly what: PickedSpot["what"];
  readonly title: string;
  /** The name of the first column. */
  readonly column: string;
  readonly table: SpotTableResponse;
  readonly picked: PickedSpot | undefined;
  readonly onPick: (spot: PickedSpot) => void;
  /** A choice beside the title. */
  readonly children?: ReactNode;
}

function columnsOf({ what, column, picked, onPick }: SpotTableProps): readonly Column<SpotRowResponse>[] {
  return [
    {
      name: column,
      sortedBy: ({ name }) => name,
      cell: ({ name }) => (
        <SpotButton
          name={name}
          isPicked={picked?.what === what && picked.name === name}
          onPick={() => {
            onPick({ what, name });
          }}
        />
      ),
    },
    {
      name: ACCURACY,
      sortedBy: ({ right }) => right,
      cell: (row) => (
        <span className={`tabular-nums ${isWeak(row) ? "text-danger" : ""}`}>{Math.round(row.right)} %</span>
      ),
    },
    {
      name: "Speed",
      sortedBy: ({ speed }) => speed,
      cell: ({ speed }) => (
        <span className="tabular-nums">{speed === undefined ? "–" : `${String(Math.round(speed))} wpm`}</span>
      ),
    },
  ];
}

/** The letters, combinations or words with enough samples. */
export function SpotTable(props: SpotTableProps) {
  const [isAll, setIsAll] = useState(false);
  const { title, table, children } = props;
  const more = moreText(table.count, isAll);
  return (
    <section aria-label={title} className="flex flex-col gap-3">
      <div className="flex h-9 items-center justify-between">
        <h2 className="text-tile font-semibold">{title}</h2>
        {children}
      </div>
      {table.count === 0 ? (
        <p>Too few samples yet.</p>
      ) : (
        <SortedTable
          label={title}
          columns={columnsOf(props)}
          rows={table.rows}
          keyOf={({ name }) => name}
          first={WORST_FIRST}
          most={rowCount(isAll)}
        />
      )}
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
