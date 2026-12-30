import type { ResultsResponse } from "../../../shared/api";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { Button } from "../../../shared/ui/button";
import { Kbd } from "../../../shared/ui/kbd";
import { worstPractice } from "../model";
import { Figure } from "./figure";
import { SpeedOverTime } from "./speed-over-time";
import type { OnPractise } from "./spot-card";
import { useWeakSpots } from "./use-weak-spots";
import { WeakSpots } from "./weak-spots";

interface ResultsScreenProps {
  /** The id of the test. */
  readonly test: string;
  readonly results: ResultsResponse;
  readonly keyboard: KeyboardChoice;
  readonly onNewTest: () => void;
  /** Starts practice of weak spots. */
  readonly onPractise: OnPractise;
}

/** The results of a test and the weak spots under them. */
export function ResultsScreen({ test, results, keyboard, onNewTest, onPractise }: ResultsScreenProps) {
  const { setScope, ...shown } = useWeakSpots(test);
  const practice = shown.report === undefined ? undefined : worstPractice(shown.report);
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      <div className="flex flex-wrap items-end justify-between gap-y-6">
        <div className="flex flex-wrap gap-x-8 gap-y-4">
          <Figure label="Speed" value={results.speed} unit="wpm" />
          <Figure label="Accuracy" value={results.accuracy} unit="%" />
          <Figure label="Consistency" value={results.consistency} unit="%" />
        </div>
        <div className="flex flex-wrap gap-2">
          <Button look="plain" onClick={onNewTest}>
            New test <Kbd>Tab</Kbd>
          </Button>
          {practice !== undefined && (
            <Button
              look="main"
              onClick={() => {
                onPractise(practice);
              }}
            >
              Practise weak spots
            </Button>
          )}
        </div>
      </div>
      <SpeedOverTime points={results.speed_by_time} />
      <WeakSpots {...shown} keyboard={keyboard} onScopeChange={setScope} onPractise={onPractise} />
    </div>
  );
}
