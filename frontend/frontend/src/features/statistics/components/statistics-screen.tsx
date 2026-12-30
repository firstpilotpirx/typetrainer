import { OptionRow } from "../../../shared/ui/choice-group";
import { countText, KINDS, PERIODS } from "../model";
import { Progress } from "./progress";
import { SpotTables } from "./spot-tables";
import type { Statistics } from "./use-statistics";

function Choices({ question, setQuestion, counted, hasFailed }: Statistics) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <OptionRow
        label="Period"
        options={PERIODS}
        chosen={question.period}
        onChoose={(period) => {
          setQuestion({ ...question, period });
        }}
      />
      <div className="flex flex-wrap items-center gap-4">
        {counted !== undefined && !hasFailed && (
          <p className="text-text-muted">{countText(counted.question.of, counted.statistics.tests)}</p>
        )}
        <OptionRow
          label="What is counted"
          options={KINDS}
          chosen={question.of}
          onChoose={(of) => {
            setQuestion({ ...question, of });
          }}
        />
      </div>
    </div>
  );
}

function Counts({ question, setQuestion, measure, setMeasure, counted, hasFailed }: Statistics) {
  if (hasFailed) return <p role="status">The statistics could not be loaded.</p>;
  if (counted === undefined) return null;
  if (counted.statistics.tests === 0) return <p role="status">No {counted.question.of} in this period.</p>;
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
      <SpotTables statistics={counted.statistics} picked={question.spot} onPick={pick} />
    </>
  );
}

/** How the user types over a period: three numbers, the progress of one, and every letter, combination and word. */
export function StatisticsScreen(statistics: Statistics) {
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-8 py-8">
      <Choices {...statistics} />
      <Counts {...statistics} />
    </div>
  );
}
