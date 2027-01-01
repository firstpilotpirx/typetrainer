import type { CorrectionsResponse } from "../../api";
import { durationText } from "../../time-text";

const MINUTE = 60;
const PERCENT = 100;

/** Seconds, or from a minute on whole minutes. */
function timeText(seconds: number): string {
  return durationText(Math.round(seconds) < MINUTE ? Math.round(seconds) : Math.round(seconds / MINUTE) * MINUTE);
}

interface CorrectionNumbersProps {
  readonly corrections: CorrectionsResponse;
  /** Also tells which part of the mistakes was corrected and which part of the time that took. */
  readonly hasShares?: boolean;
}

/** What mistakes and their corrections cost. */
export function CorrectionNumbers({ corrections, hasShares = false }: CorrectionNumbersProps) {
  const { mistakes, corrected, left, erased, seconds, share } = corrections;
  const numbers = [
    ["Mistakes", mistakes],
    ["Corrected", corrected, mistakes > 0 && `${String(Math.round((corrected / mistakes) * PERCENT))} % of them`],
    ["Left wrong", left],
    ["Erased letters", erased],
    ["Time on corrections", timeText(seconds), `${String(Math.round(share))} % of the typing`],
  ] as const;
  return (
    <div className="flex flex-wrap gap-x-12 gap-y-4">
      {numbers.map(([label, value, note]) => (
        <div key={label} role="group" aria-label={label}>
          <p className="text-text-muted">{label}</p>
          <p className="mt-1 font-code text-count font-semibold tabular-nums">{value}</p>
          {hasShares && note && <p className="mt-2 text-small text-text-muted">{note}</p>}
        </div>
      ))}
    </div>
  );
}
