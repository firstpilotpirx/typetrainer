import type { ReactNode } from "react";

interface ChoiceGroupProps {
  /** What is chosen, for a screen reader. */
  readonly label: string;
  /** Options of one group. */
  readonly children: ReactNode;
}

/** One choice of a few, in a row; the arrow keys move it. */
export function ChoiceGroup({ label, children }: ChoiceGroupProps) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="flex w-fit flex-wrap gap-0.5 rounded-control border border-border bg-background p-0.5"
    >
      {children}
    </div>
  );
}
