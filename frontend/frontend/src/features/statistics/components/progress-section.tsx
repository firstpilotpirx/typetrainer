import type { ReactNode } from "react";
import { Button } from "../../../shared/ui/button";

interface ProgressSectionProps {
  readonly title: string;
  /** The picked letter, combination or word the line is of. */
  readonly name: string | undefined;
  /** What the button that leaves the picked one says. */
  readonly back: string;
  readonly onBack: () => void;
  readonly children: ReactNode;
}

/** The name of a line over it, with the way back from a picked spot. */
export function ProgressSection({ title, name, back, onBack, children }: ProgressSectionProps) {
  return (
    <section className="flex flex-col gap-3">
      <div className="flex h-8 items-center gap-3">
        <h2 className="text-tile font-semibold">
          {title}
          {name !== undefined && <span className="font-code text-accent"> {name}</span>}
        </h2>
        {name !== undefined && (
          <Button look="small" onClick={onBack}>
            {back}
          </Button>
        )}
      </div>
      {children}
    </section>
  );
}
