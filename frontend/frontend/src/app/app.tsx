import { ResultsScreen } from "../features/results";
import { TypingScreen, useTyping } from "../features/typing-test";
import { systemClock } from "../shared/clock";
import { AppBar } from "./app-bar";
import { Banner } from "./banner";

const PLACES = [{ id: "test", label: "Test" }] as const;

/** The whole page: the menu and the screen it opens. */
export function App() {
  const { view, session } = useTyping(systemClock);
  const { test, results, seconds, silent, trouble } = view;
  const startNewTest = () => {
    session.newTest();
  };
  return (
    <>
      <AppBar
        places={PLACES}
        current="test"
        onOpen={() => {
          if (results !== undefined) startNewTest();
        }}
      />
      {silent && (
        <Banner title="The trainer does not answer.">
          Start it in a terminal: <code className="font-code">typetrainer serve</code>
        </Banner>
      )}
      {!silent && trouble !== undefined && <Banner title="The trainer could not do its part.">{trouble}</Banner>}
      <main className="px-8">
        {results !== undefined && <ResultsScreen results={results} onNewTest={startNewTest} />}
        {test !== undefined && (
          <TypingScreen
            {...test}
            seconds={seconds}
            onSecondsChange={(chosen) => {
              session.chooseLength(chosen);
            }}
          />
        )}
      </main>
    </>
  );
}
