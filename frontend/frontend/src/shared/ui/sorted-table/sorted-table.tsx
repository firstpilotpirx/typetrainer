import { type ReactNode, useState } from "react";
import { SortButton } from "./sort-button";
import { nextSort, type Sort, sortRows, type SortValue } from "./sort-rows";

export interface Column<Row> {
  /** Its head; no other column of the table has the same. */
  readonly name: string;
  readonly sortedBy: (row: Row) => SortValue;
  readonly cell: (row: Row) => ReactNode;
}

interface SortedTableProps<Row> {
  readonly label: string;
  readonly columns: readonly Column<Row>[];
  readonly rows: readonly Row[];
  readonly keyOf: (row: Row) => string | number;
  /** The order the rows come in, when a column gives it. */
  readonly first?: Sort;
  /** How many rows are shown; all of them without it. */
  readonly most?: number;
}

/** Rows in the order of the clicked column. */
export function SortedTable<Row>({ label, columns, rows, keyOf, first, most }: SortedTableProps<Row>) {
  const [sort, setSort] = useState(first);
  const by = columns.find(({ name }) => name === sort?.by);
  const sorted = by === undefined ? rows : sortRows(rows, by.sortedBy, sort?.isReversed === true);
  return (
    <div className="overflow-x-auto rounded-table border border-border">
      <table aria-label={label} className="w-full">
        <thead className="bg-background">
          <tr className="text-text-muted">
            {columns.map(({ name }) => (
              <SortButton
                key={name}
                name={name}
                sort={sort}
                isFirst={sort?.by === first?.by && sort?.isReversed === first?.isReversed}
                onSort={() => {
                  setSort(nextSort(sort, name));
                }}
              />
            ))}
          </tr>
        </thead>
        <tbody>
          {sorted.slice(0, most).map((row) => (
            <tr key={keyOf(row)} className="border-t border-border">
              {columns.map(({ name, cell }) => (
                <td key={name} className="px-3 py-2">
                  {cell(row)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
