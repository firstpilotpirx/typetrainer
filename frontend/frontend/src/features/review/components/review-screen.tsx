import { useCallback, useEffect } from "react";
import type { TestReviewResponse } from "../../../shared/api";
import { useAnswer } from "../../../shared/answer";
import { durationText, momentText } from "../../../shared/time-text";
import { Button } from "../../../shared/ui/button";
import { CorrectionNumbers } from "../../../shared/ui/correction-numbers";
import { loadReview } from "../data";
import { MistakeTable } from "./mistake-table";
import { TypedText } from "./typed-text";

/** Shows a screen from its top, and after it the one before where the user left it. */
function useOwnTop(): void {
  useEffect(() => {
    const before = window.scrollY;
    window.scrollTo(0, 0);
    return () => {
      window.scrollTo(0, before);
    };
  }, []);
}

function summaryOf({ seconds, speed, accuracy }: TestReviewResponse): string {
  return `${durationText(seconds)} · ${String(Math.round(speed))} wpm · ${String(Math.round(accuracy))} %`;
}

interface ReviewScreenProps {
  /** The id of the test. */
  readonly test: string;
  /** Where the way back leads. */
  readonly back: string;
  readonly onBack: () => void;
}

/** What the user typed in one test, and how each mistake ended. */
export function ReviewScreen({ test, back, onBack }: ReviewScreenProps) {
  useOwnTop();
  const load = useCallback(() => loadReview(test), [test]);
  const { value: review, silent, trouble } = useAnswer(true, load);
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-4">
          <Button look="back" onClick={onBack}>
            {`← ${back}`}
          </Button>
          {review && <h2 className="text-tile font-semibold">{momentText(review.started_at)}</h2>}
        </div>
        {review && <p className="text-text-muted">{summaryOf(review)}</p>}
      </div>
      {(silent || trouble !== undefined) && <p role="status">The test could not be loaded.</p>}
      {review && (
        <>
          <CorrectionNumbers corrections={review.corrections} />
          <TypedText text={review.text} />
          <MistakeTable mistakes={review.mistakes} />
        </>
      )}
    </div>
  );
}
