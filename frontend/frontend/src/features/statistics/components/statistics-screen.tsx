import type { StatisticsKindRequest } from "../../../shared/api";
import { type KeyboardChoice, KeyboardMap } from "../../../shared/keyboard";
import { OptionRow } from "../../../shared/ui/choice-group";
import { countText, KINDS, PERIODS, VIEWS } from "../model";
import { NotLoaded } from "./not-loaded";
import { Progress } from "./progress";
import { SpotTables } from "./spot-tables";
import { TestHistory } from "./test-history";
import type { Statistics } from "./use-statistics";
import { WeakSpots } from "./weak-spots";

/** How many tests or exercises the open view counts; nothing until it knows. */
function countOf({ view, typing, history }: Statistics): string | undefined {
  if (view === "history") {
    const { counted, hasFailed } = history;
    return counted && !hasFailed ? countText(counted.of, counted.tests.count) : undefined;
  }
  const { counted, hasFailed } = typing;
  return counted && !hasFailed ? countText(counted.question.of, counted.statistics.tests) : undefined;
}

function Choices(statistics: Statistics) {
  const { view, setView, question, setQuestion } = statistics;
  const count = countOf(statistics);
  return (
    <>
      <OptionRow label="View" options={VIEWS} chosen={view} onChoose={setView} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <OptionRow
          label="Period"
          options={PERIODS}
          chosen={question.period}
          onChoose={(period) => {
            setQuestion({ ...question, period });
          }}
        />
        {view !== "weak" && (
          <div className="flex flex-wrap items-center gap-4">
            {count !== undefined && <p className="text-text-muted">{count}</p>}
            <OptionRow
              label="What is counted"
              options={KINDS}
              chosen={question.of}
              onChoose={(of) => {
                setQuestion({ ...question, of });
              }}
            />
          </div>
        )}
      </div>
    </>
  );
}

interface StatisticsScreenProps extends Statistics {
  readonly keyboard: KeyboardChoice;
  /** Opens the review of a test by its id. */
  readonly onOpenTest: (test: string) => void;
}

function NoTests({ of }: { readonly of: StatisticsKindRequest }) {
  return <p role="status">No {of} in this period.</p>;
}

/** Three numbers, the progress of one, the keyboard, and every letter, combination and word. */
function Typing({ question, setQuestion, measure, setMeasure, typing, keyboard }: StatisticsScreenProps) {
  const { counted, hasFailed } = typing;
  if (hasFailed) return <NotLoaded />;
  if (counted === undefined) return null;
  if (counted.statistics.tests === 0) return <NoTests of={counted.question.of} />;
  const pick = (spot: typeof question.spot) => {
    setQuestion({ ...question, spot });
  };
  return (
    <>
      <Progress
        counted={counted}
        measure={measure}
        onMeasure={setMeasure}
        onShowEverything={() => {
          pick(undefined);
        }}
      />
      <KeyboardMap
        letters={counted.statistics.letters.rows}
        choice={keyboard}
        hint="Click a letter to see its progress."
        picked={question.spot?.what === "letters" ? question.spot.name : ""}
        onPick={(name) => {
          pick({ what: "letters", name });
        }}
      />
      <SpotTables statistics={counted.statistics} picked={question.spot} onPick={pick} />
    </>
  );
}

function History({ history, onOpenTest }: StatisticsScreenProps) {
  const { counted, hasFailed } = history;
  if (hasFailed) return <NotLoaded />;
  if (counted === undefined) return null;
  if (counted.tests.count === 0) return <NoTests of={counted.of} />;
  return <TestHistory tests={counted.tests} onOpen={onOpenTest} />;
}

/** How the user types over a period: the typing as a whole, the weak spots, or the tests one by one. */
export function StatisticsScreen(statistics: StatisticsScreenProps) {
  const { view, weak } = statistics;
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      <Choices {...statistics} />
      {view === "typing" && <Typing {...statistics} />}
      {view === "weak" && <WeakSpots {...weak} />}
      {view === "history" && <History {...statistics} />}
    </div>
  );
}
