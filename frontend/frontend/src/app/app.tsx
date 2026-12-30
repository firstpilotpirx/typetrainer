import { practiceName, practiceRequest, PracticeScreen, usePractice } from "../features/practice";
import { ResultsScreen } from "../features/results";
import { TypingScreen, useTyping } from "../features/typing-test";
import { systemClock } from "../shared/clock";
import { AppBar } from "./app-bar";
import { Banner } from "./banner";

const PLACES = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
] as const;

/** The present test, or the results of the last one. */
function TestOrResults({ view, session }: ReturnType<typeof useTyping>) {
  const { test, results, finished, seconds, practice } = view;
  return (
    <>
      {results !== undefined && finished !== undefined && (
        <ResultsScreen
          test={finished}
          results={results}
          onNewTest={() => {
            session.newTest();
          }}
          onPractise={(chosen) => {
            session.start(chosen);
          }}
        />
      )}
      {test !== undefined && (
        <TypingScreen
          {...test}
          title={practice === undefined ? undefined : `Practice: ${practiceName(practice)}`}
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

/** The whole page: the menu and the screen it opens. */
export function App() {
  const { view, session } = useTyping(systemClock);
  const { results, practice, resting } = view;
  const { choice, setChoice, groups, mistakes, ...calls } = usePractice(resting);
  const silent = view.silent || calls.silent;
  const trouble = view.trouble ?? calls.trouble;
  const isPractice = resting || practice !== undefined;
  const open = (place: string) => {
    if (place === "practice") session.rest();
    else if (isPractice || results !== undefined) session.start();
  };
  return (
    <>
      <AppBar places={PLACES} current={isPractice ? "practice" : "test"} onOpen={open} />
      {silent && (
        <Banner title="The trainer does not answer.">
          Start it in a terminal: <code className="font-code">typetrainer serve</code>
        </Banner>
      )}
      {!silent && trouble !== undefined && <Banner title="The trainer could not do its part.">{trouble}</Banner>}
      <main className="px-8">
        {resting && (
          <PracticeScreen
            choice={choice}
            groups={groups}
            mistakes={mistakes}
            onChange={setChoice}
            onStart={() => {
              session.start(practiceRequest(choice));
            }}
          />
        )}
        <TestOrResults view={view} session={session} />
      </main>
    </>
  );
}
