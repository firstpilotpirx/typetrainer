import { useState } from "react";
import { practiceName, practiceRequest, PracticeScreen, usePractice } from "../features/practice";
import { ResultsScreen } from "../features/results";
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

/** The present test, or the results of the last one. */
function TestOrResults({ view, session, keyboard }: Typing & { readonly keyboard: KeyboardChoice }) {
  const { test, results, finished, seconds } = view;
  return (
    <>
      {results !== undefined && finished !== undefined && (
        <ResultsScreen
          test={finished}
          results={results}
          keyboard={keyboard}
          onNewTest={() => {
            session.newTest();
          }}
          onPractise={(spots) => {
            session.practise({ spots });
          }}
        />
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

/** The whole page: the menu and the screen it opens. */
export function App() {
  const { view, session } = useTyping(systemClock);
  const { results, resting } = view;
  const [isStatistics, setIsStatistics] = useState(false);
  const place = placeOf(view, isStatistics);
  const practice = usePractice(resting && !isStatistics);
  const statistics = useStatistics(place === "statistics");
  const silent = view.silent || practice.silent;
  const trouble = view.trouble ?? practice.trouble;
  const keyboard: KeyboardChoice = {
    keyboard: view.keyboard,
    layout: view.layout,
    onChoose: (change) => {
      session.chooseKeyboard(change);
    },
  };
  const open = (next: string) => {
    setIsStatistics(next === "statistics");
    if (next !== "test") session.rest();
    else if (place !== "test" || results !== undefined) session.start();
  };
  return (
    <>
      <AppBar places={PLACES} current={place} onOpen={open} />
      {silent && (
        <Banner title="The trainer does not answer.">
          Start it in a terminal: <code className="font-code">typetrainer serve</code>
        </Banner>
      )}
      {!silent && trouble !== undefined && <Banner title="The trainer could not do its part.">{trouble}</Banner>}
      <main className="px-8">
        {place === "statistics" && <StatisticsScreen {...statistics} keyboard={keyboard} />}
        {resting && place === "practice" && <Practice session={session} practice={practice} />}
        <TestOrResults view={view} session={session} keyboard={keyboard} />
      </main>
    </>
  );
}
