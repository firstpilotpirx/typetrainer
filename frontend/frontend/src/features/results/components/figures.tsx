import type { ReactNode } from "react";
import type { ResultsResponse } from "../../../shared/api";
import { Figure } from "./figure";

interface FiguresProps {
  readonly results: ResultsResponse;
  /** The buttons beside the numbers. */
  readonly children: ReactNode;
}

/** The large numbers of the results and what to do next. */
export function Figures({ results, children }: FiguresProps) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-y-6">
      <div className="flex flex-wrap gap-x-8 gap-y-4">
        <Figure label="Speed" value={results.speed} unit="wpm" />
        <Figure label="Accuracy" value={results.accuracy} unit="%" />
        <Figure label="Consistency" value={results.consistency} unit="%" />
      </div>
      <div className="flex flex-wrap gap-2">{children}</div>
    </div>
  );
}
