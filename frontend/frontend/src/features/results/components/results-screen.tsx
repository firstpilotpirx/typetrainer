import type { ReactNode } from "react";
import type { LadderSpotRequest, ResultsResponse } from "../../../shared/api";
import type { KeyboardChoice } from "../../../shared/keyboard";
import { Button } from "../../../shared/ui/button";
import { Kbd } from "../../../shared/ui/kbd";
import { worstSpots } from "../model";
import { Figures } from "./figures";
import { SpeedOverTime } from "./speed-over-time";
import type { OnLearn } from "./spot-card";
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
  /** Starts practice of weak spots by steps. */
  readonly onPractise: (spots: readonly LadderSpotRequest[]) => void;
  readonly onLearn: OnLearn;
  /** The ways on from a lesson; nothing after other tests. */
  readonly lesson?: LessonWays | undefined;
}

interface LessonWays {
  readonly onCourses: () => void;
  /** The button of the next lesson, if there is one. */
  readonly next: ReactNode;
}

function ReviewButton({ onReview }: Pick<ResultsScreenProps, "onReview">) {
  return (
    <Button look="plain" onClick={onReview}>
      What you typed
    </Button>
  );
}

/** The numbers of a test and the weak spots under them. */
function TestResults({ test, results, keyboard, onNewTest, onReview, onPractise, onLearn }: ResultsScreenProps) {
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
      <WeakSpots {...shown} keyboard={keyboard} onScopeChange={setScope} onLearn={onLearn} />
    </>
  );
}

/** The buttons after practice by steps or a lesson. */
function WaysOn({ onNewTest, onReview, lesson }: Pick<ResultsScreenProps, "onNewTest" | "onReview" | "lesson">) {
  return (
    <>
      <ReviewButton onReview={onReview} />
      {lesson !== undefined && (
        <Button look="plain" onClick={lesson.onCourses}>
          Courses
        </Button>
      )}
      <Button look={lesson === undefined ? "main" : "plain"} onClick={onNewTest}>
        {lesson === undefined ? "Practise again" : "Again"} <Kbd>Tab</Kbd>
      </Button>
      {lesson?.next}
    </>
  );
}

/** The results of a test, or of practice by steps or a lesson with what each item reached. */
export function ResultsScreen(props: ResultsScreenProps) {
  const { results, lesson } = props;
  const { trained } = results;
  const isLesson = lesson !== undefined;
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      {trained === undefined ? (
        <TestResults {...props} />
      ) : (
        <>
          <Figures results={results} isLesson={isLesson}>
            <WaysOn {...props} />
          </Figures>
          <TrainedMistakes trained={trained} isLesson={isLesson} />
          <SpeedOverTime
            title={`Speed during the ${isLesson ? "lesson" : "practice"}`}
            points={results.speed_by_time}
          />
        </>
      )}
    </div>
  );
}
