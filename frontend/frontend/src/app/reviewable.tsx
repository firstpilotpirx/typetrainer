import type { ReactNode } from "react";
import { ReviewScreen } from "../features/review";

/** Whose review is open. */
export interface Reviewed {
  /** The id of the test whose review is open. */
  readonly reviewed: string | undefined;
  /** Opens the review of a test, or closes it. */
  readonly onReview: (test?: string) => void;
}

interface ReviewableProps extends Reviewed {
  /** What the way back says. */
  readonly back: string;
  readonly children: ReactNode;
}

/** A screen, or the review of one of its tests in its place; the screen waits as the user left it. */
export function Reviewable({ reviewed, onReview, back, children }: ReviewableProps) {
  return (
    <>
      <div hidden={reviewed !== undefined}>{children}</div>
      {reviewed !== undefined && (
        <ReviewScreen
          test={reviewed}
          back={back}
          onBack={() => {
            onReview();
          }}
        />
      )}
    </>
  );
}
