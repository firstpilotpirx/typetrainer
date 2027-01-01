import type { WeakRowResponse } from "../../../shared/api";
import { type Column, SortedTable } from "../../../shared/ui/sorted-table";
import { type PickedSpot, stateText, WEAK_STATES, type WeakKind } from "../model";
import { SpotButton } from "./spot-button";

function lookOf(state: WeakRowResponse["state"]): string {
  if (state === "same") return "text-text-muted";
  return state === "learned" || state === "better" ? "text-success" : "text-danger";
}

interface WeakTableProps {
  readonly kind: WeakKind;
  readonly rows: readonly WeakRowResponse[];
  readonly picked: PickedSpot | undefined;
  readonly onPick: (spot: PickedSpot) => void;
}

function columnsOf({ kind, picked, onPick }: WeakTableProps): readonly Column<WeakRowResponse>[] {
  return [
    {
      name: kind.column,
      sortedBy: ({ name }) => name,
      cell: ({ name }) => (
        <SpotButton
          name={name}
          isPicked={picked?.name === name}
          onPick={() => {
            onPick({ what: kind.what, name });
          }}
        />
      ),
    },
    {
      name: "Right then",
      sortedBy: ({ then }) => then,
      cell: ({ then }) => <span className="text-text-muted tabular-nums">{Math.round(then)} %</span>,
    },
    {
      name: "Right now",
      sortedBy: ({ now }) => now,
      cell: ({ now }) => <span className="tabular-nums">{Math.round(now)} %</span>,
    },
    {
      name: "Progress",
      sortedBy: ({ state }) => WEAK_STATES.indexOf(state),
      cell: ({ state }) => <span className={`font-medium ${lookOf(state)}`}>{stateText(state)}</span>,
    },
  ];
}

/** Every weak spot of a kind with its share of right ones then and now. */
export function WeakTable(props: WeakTableProps) {
  const { kind, rows } = props;
  return (
    <SortedTable
      key={kind.what}
      label={`Weak ${kind.what}`}
      columns={columnsOf(props)}
      rows={rows}
      keyOf={({ name }) => name}
    />
  );
}
