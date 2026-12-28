import type { ResultsResponse } from "../../../shared/api";
import { Kbd } from "../../../shared/ui/kbd";
import { Button } from "./button";
import { Figure } from "./figure";
import { SpeedOverTime } from "./speed-over-time";

interface ResultsScreenProps {
  readonly results: ResultsResponse;
  readonly onNewTest: () => void;
}

/** The results of a test. */
export function ResultsScreen({ results, onNewTest }: ResultsScreenProps) {
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      <div className="flex flex-wrap items-end justify-between gap-y-6">
        <div className="flex flex-wrap gap-x-8 gap-y-4">
          <Figure label="Speed" value={results.speed} unit="wpm" />
          <Figure label="Accuracy" value={results.accuracy} unit="%" />
          <Figure label="Consistency" value={results.consistency} unit="%" />
        </div>
        <Button onClick={onNewTest}>
          New test <Kbd>Tab</Kbd>
        </Button>
      </div>
      <SpeedOverTime points={results.speed_by_time} />
    </div>
  );
}
