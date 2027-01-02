import { wishName } from "../features/courses";
import { ResultsScreen } from "../features/results";
import { TypingScreen } from "../features/typing-test";
import { NextLesson } from "./next-lesson";
import { Reviewable } from "./reviewable";
import type { Page, Typing } from "./use-page";

/** What is trained; nothing in a normal test. */
function titleOf({ test, lesson }: Typing["view"]): string | undefined {
  if (lesson !== undefined) return `Lesson: ${wishName(lesson)}`;
  return test?.steps && `Practice: ${test.steps.spots.map(({ name }) => name).join(" ")}`;
}

/** The results of the last test. */
function Results({ view, session, keyboard, learning, reviewed, onReview }: Page) {
  const { results, finished, lesson } = view;
  if (results === undefined || finished === undefined) return null;
  return (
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
        onLearn={({ what, name }) => {
          learning.onLearn({ what, items: [name] });
        }}
        lesson={lesson && { onCourses: learning.onCourses, next: <NextLesson learning={learning} /> }}
      />
    </Reviewable>
  );
}

/** The present test, or the results of the last one. */
export function TestOrResults(page: Page) {
  const { view, session, keyboard } = page;
  const { test, seconds, lesson, steps } = view;
  const isTest = lesson === undefined && steps === undefined;
  return (
    <>
      <Results {...page} />
      {test !== undefined && (
        <TypingScreen
          {...test}
          title={titleOf(view)}
          seconds={seconds}
          onSecondsChange={(chosen) => {
            session.chooseLength(chosen);
          }}
          held={view.held}
          choice={keyboard}
          isKeyboardShown={isTest ? view.keyboardInTests : view.keyboardInLessons}
          onKeyboardShownChange={(isShown) => {
            session.showKeyboard(isShown);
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
