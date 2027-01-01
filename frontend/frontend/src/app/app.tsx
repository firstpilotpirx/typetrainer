import { type ReactNode, useState } from "react";
import { practiceName, practiceRequest, PracticeScreen, usePractice } from "../features/practice";
import { ResultsScreen } from "../features/results";
import { ReviewScreen } from "../features/review";
import { StatisticsScreen, useStatistics } from "../features/statistics";
import { TypingScreen, useTyping } from "../features/typing-test";
import { systemClock } from "../shared/clock";
import type { KeyboardChoice } from "../shared/keyboard";
import { AppBar } from "./app-bar";
import { Banner } from "./banner";

const PLACES = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
] as const;

type Place = (typeof PLACES)[number]["id"];
type Typing = ReturnType<typeof useTyping>;

/** What is trained; nothing in a normal test. */
function titleOf({ test, practice }: Typing["view"]): string | undefined {
  if (test?.steps !== undefined) return `Practice: ${test.steps.spots.map(({ name }) => name).join(" ")}`;
  return practice && `Practice: ${practiceName(practice)}`;
}

interface Reviewed {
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
function Reviewable({ reviewed, onReview, back, children }: ReviewableProps) {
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

interface TestOrResultsProps extends Typing, Reviewed {
  readonly keyboard: KeyboardChoice;
}

/** The present test, or the results of the last one. */
function TestOrResults({ view, session, keyboard, reviewed, onReview }: TestOrResultsProps) {
  const { test, results, finished, seconds } = view;
  return (
    <>
      {results !== undefined && finished !== undefined && (
        <Reviewable reviewed={reviewed === finished ? reviewed : undefined} onReview={onReview} back="Results">
          <ResultsScreen
            test={finished}
            results={results}
            keyboard={keyboard}
            onNewTest={() => {
              session.newTest();
            }}
            onReview={() => {
              onReview(finished);
            }}
            onPractise={(spots) => {
              session.practise({ spots });
            }}
          />
        </Reviewable>
      )}
      {test !== undefined && (
        <TypingScreen
          {...test}
          title={titleOf(view)}
          seconds={seconds}
          onSecondsChange={(chosen) => {
            session.chooseLength(chosen);
          }}
          enterAtLineEnd={view.enterAtLineEnd}
          onEnterAtLineEndChange={(chosen) => {
            session.chooseEnterAtLineEnd(chosen);
          }}
        />
      )}
    </>
  );
}

/** What to train, and the start of it. */
function Practice({
  session,
  practice,
}: {
  readonly session: Typing["session"];
  readonly practice: ReturnType<typeof usePractice>;
}) {
  const { choice, setChoice, groups, mistakes } = practice;
  return (
    <PracticeScreen
      choice={choice}
      groups={groups}
      mistakes={mistakes}
      onChange={setChoice}
      onStart={() => {
        if (choice.mode === "full") session.start(practiceRequest(choice));
        else session.practise({ of: choice.of });
      }}
    />
  );
}

/** The open place of the menu. */
function placeOf({ resting, practice, steps }: Typing["view"], isStatistics: boolean): Place {
  if (resting) return isStatistics ? "statistics" : "practice";
  return practice === undefined && steps === undefined ? "test" : "practice";
}

interface TroubleProps {
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer refused. */
  readonly trouble: string | undefined;
}

/** What is wrong with the trainer, over every screen. */
function Trouble({ silent, trouble }: TroubleProps) {
  return (
    <>
      {silent && (
        <Banner title="The trainer does not answer.">
          Start it in a terminal: <code className="font-code">typetrainer serve</code>
        </Banner>
      )}
      {!silent && trouble !== undefined && <Banner title="The trainer could not do its part.">{trouble}</Banner>}
    </>
  );
}

/** The whole page: the menu and the screen it opens. */
export function App() {
  const { view, session } = useTyping(systemClock);
  const { results, resting } = view;
  const [isStatistics, setIsStatistics] = useState(false);
  const [reviewed, onReview] = useState<string>();
  const place = placeOf(view, isStatistics);
  const practice = usePractice(resting && !isStatistics);
  const statistics = useStatistics(place === "statistics");
  const keyboard: KeyboardChoice = {
    keyboard: view.keyboard,
    layout: view.layout,
    onChoose: (change) => {
      session.chooseKeyboard(change);
    },
  };
  const open = (next: string) => {
    setIsStatistics(next === "statistics");
    onReview(undefined);
    if (next !== "test") session.rest();
    else if (place !== "test" || results !== undefined) session.start();
  };
  return (
    <>
      <AppBar places={PLACES} current={place} onOpen={open} />
      <Trouble silent={view.silent || practice.silent} trouble={view.trouble ?? practice.trouble} />
      <main className="px-8">
        {place === "statistics" && (
          <Reviewable reviewed={reviewed} onReview={onReview} back="All tests">
            <StatisticsScreen {...statistics} keyboard={keyboard} onOpenTest={onReview} />
          </Reviewable>
        )}
        {resting && place === "practice" && <Practice session={session} practice={practice} />}
        <TestOrResults view={view} session={session} keyboard={keyboard} reviewed={reviewed} onReview={onReview} />
      </main>
    </>
  );
}
