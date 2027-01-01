import type { ResultsResponse } from "../../../shared/api";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { Button } from "../../../shared/ui/button";
import { Kbd } from "../../../shared/ui/kbd";
import { worstSpots } from "../model";
import { Figures } from "./figures";
import { SpeedOverTime } from "./speed-over-time";
import type { OnPractise } from "./spot-card";
import { TrainedMistakes } from "./trained-mistakes";
import { useWeakSpots } from "./use-weak-spots";
import { WeakSpots } from "./weak-spots";

interface ResultsScreenProps {
  /** The id of the test. */
  readonly test: string;
  readonly results: ResultsResponse;
  readonly keyboard: KeyboardChoice;
  /** Starts another test like this one. */
  readonly onNewTest: () => void;
  /** Shows what was typed in the test. */
  readonly onReview: () => void;
  /** Starts practice of weak spots. */
  readonly onPractise: OnPractise;
}

function ReviewButton({ onReview }: Pick<ResultsScreenProps, "onReview">) {
  return (
    <Button look="plain" onClick={onReview}>
      What you typed
    </Button>
  );
}

/** The numbers of a test and the weak spots under them. */
function TestResults({ test, results, keyboard, onNewTest, onReview, onPractise }: ResultsScreenProps) {
  const { setScope, ...shown } = useWeakSpots(test);
  const spots = shown.report === undefined ? [] : worstSpots(shown.report);
  return (
    <>
      <Figures results={results}>
        <Button look="plain" onClick={onNewTest}>
          New test <Kbd>Tab</Kbd>
        </Button>
        <ReviewButton onReview={onReview} />
        {spots.length > 0 && (
          <Button
            look="main"
            onClick={() => {
              onPractise(spots);
            }}
          >
            Practise weak spots
          </Button>
        )}
      </Figures>
      <SpeedOverTime title="Speed during the test" points={results.speed_by_time} />
      <WeakSpots {...shown} keyboard={keyboard} onScopeChange={setScope} onPractise={onPractise} />
    </>
  );
}

/** The results of a test, or of practice by steps with what each mistake reached. */
export function ResultsScreen(props: ResultsScreenProps) {
  const { results, onNewTest, onReview } = props;
  const { trained } = results;
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      {trained === undefined ? (
        <TestResults {...props} />
      ) : (
        <>
          <Figures results={results}>
            <ReviewButton onReview={onReview} />
            <Button look="main" onClick={onNewTest}>
              Practise again <Kbd>Tab</Kbd>
            </Button>
          </Figures>
          <TrainedMistakes trained={trained} />
          <SpeedOverTime title="Speed during the practice" points={results.speed_by_time} />
        </>
      )}
    </div>
  );
}
