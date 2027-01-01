import type { ReactNode } from "react";

interface TileProps {
  readonly label: string;
  readonly value: ReactNode;
  readonly unit: string;
  readonly isChosen: boolean;
  readonly onChoose: () => void;
  /** What stands under the number. */
  readonly children: ReactNode;
}

/** A large number; the chosen one is drawn below. */
export function Tile({ label, value, unit, isChosen, onChoose, children }: TileProps) {
  const look = isChosen ? "border-accent" : "border-border hover:bg-surface-hover";
  return (
    <button
      type="button"
      aria-pressed={isChosen}
      className={`flex cursor-pointer flex-col items-start rounded-card border bg-surface px-5 py-3 ${look}`}
      onClick={onChoose}
    >
      <span className="py-1 text-text-muted">{label}</span>
      <span className="h-11 font-code text-number font-semibold tabular-nums">
        {value}
        <span className="ml-2 text-tile font-normal text-text-muted">{unit}</span>
      </span>
      {children}
    </button>
  );
}
