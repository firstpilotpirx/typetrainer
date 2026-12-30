import { type Keys, KeyCap } from "./key-cap";

/** How far each column of the left half stands down, from the outer to the inner one; the right half mirrors it. */
const DOWN = ["1.625rem", "1.375rem", "0.5rem", "0rem", "0.5rem", "0.875rem"];
/** The same for the keys of the thumb. */
const THUMBS = ["0rem", "0.5rem", "1rem"];
const GAP = { gap: "0.375rem" };

/** The sizes of a half by the count of its columns: its width and where the thumb of the left hand begins. */
const NARROW = { columns: 5, width: "19.25rem", thumb: "11.25rem" };
const WIDE = { columns: 6, width: "22.875rem", thumb: "14.875rem" };
/** The thumb of the right hand begins left of its half. */
const RIGHT_THUMB = "-2.5rem";

interface HalfProps {
  readonly rows: readonly string[];
  readonly isRight: boolean;
  readonly keys: Keys;
}

function Half({ rows, isRight, keys }: HalfProps) {
  const { columns, width, thumb } = rows[0]?.length === NARROW.columns ? NARROW : WIDE;
  const downs = DOWN.slice(-columns);
  const [lowest] = downs;
  const [columnDowns, thumbDowns] = isRight ? [downs.toReversed(), THUMBS.toReversed()] : [downs, THUMBS];
  return (
    <div role="group" aria-label={isRight ? "Right half" : "Left half"} style={{ width }}>
      <div
        className="grid"
        style={{ ...GAP, gridTemplateColumns: `repeat(${String(columns)}, max-content)`, paddingBottom: lowest }}
      >
        {rows.map((row, line) =>
          Array.from(row, (name, column) => (
            <KeyCap
              key={`${String(line)} ${String(column)}`}
              name={name}
              keys={keys}
              style={{ top: columnDowns.at(column) }}
            />
          )),
        )}
      </div>
      <div className="mt-3 flex" style={{ ...GAP, marginLeft: isRight ? RIGHT_THUMB : thumb, paddingBottom: "1rem" }}>
        {thumbDowns.map((top) => (
          <KeyCap key={top} name=" " keys={keys} style={{ top }} />
        ))}
      </div>
    </div>
  );
}

interface DactylBoardProps {
  readonly halves: Readonly<Record<"left" | "right", readonly string[]>>;
  readonly keys: Keys;
}

/** A keyboard of two halves with columns of different heights and three keys for each thumb. */
export function DactylBoard({ halves, keys }: DactylBoardProps) {
  return (
    <div className="flex" style={{ gap: "6rem" }}>
      <Half rows={halves.left} isRight={false} keys={keys} />
      <Half rows={halves.right} isRight keys={keys} />
    </div>
  );
}
