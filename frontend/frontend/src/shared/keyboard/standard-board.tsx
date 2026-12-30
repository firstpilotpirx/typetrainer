import { type Keys, KeyCap } from "./key-cap";

/** The signs right of the ten keys of a row, and how far the row stands in. */
const ENDS = [
  ["[]", "0"],
  ["'", "0.9375rem"],
  ["", "2.625rem"],
] as const;
const GAP = { gap: "0.375rem" };
const SPACE_BAR = { width: "21.375rem", marginLeft: "11.875rem" };

interface StandardBoardProps {
  readonly rows: readonly string[];
  readonly keys: Keys;
}

/** An ordinary keyboard: three rows, each a little further right, and the space bar. */
export function StandardBoard({ rows, keys }: StandardBoardProps) {
  return (
    <div role="group" aria-label="Rows" className="flex flex-col" style={GAP}>
      {ENDS.map(([signs, marginLeft], at) => (
        <div key={marginLeft} className="flex" style={{ ...GAP, marginLeft }}>
          {Array.from(`${rows.at(at) ?? ""}${signs}`, (name) => (
            <KeyCap key={name} name={name} keys={keys} />
          ))}
        </div>
      ))}
      <KeyCap name=" " keys={keys} style={SPACE_BAR} />
    </div>
  );
}
