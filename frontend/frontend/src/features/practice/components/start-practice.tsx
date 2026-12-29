import { Button } from "../../../shared/ui/button";

interface StartPracticeProps {
  readonly look: "main" | "small";
  readonly canStart: boolean;
  /** What the text is made of, or why there is none. */
  readonly hint: string;
  readonly onStart: () => void;
}

/** The start of the practice, and what its text is made of. */
export function StartPractice({ look, canStart, hint, onStart }: StartPracticeProps) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button look={look} disabled={!canStart} onClick={onStart}>
        Start
      </Button>
      <p role="status" className="text-text-muted">
        {hint}
      </p>
    </div>
  );
}
