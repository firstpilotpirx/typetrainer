import type { TestListResponse, TestRowResponse } from "../../../shared/api";
import { durationText, momentText } from "../../../shared/time-text";
import { CorrectionNumbers } from "../../../shared/ui/correction-numbers";
import { type Column, SortedTable } from "../../../shared/ui/sorted-table";
import { cutText } from "../model";

const TEST = "Test";
/** The order the trainer gives. */
const NEWEST_FIRST = { by: TEST, isReversed: true };

function columnsOf(onOpen: (test: string) => void): readonly Column<TestRowResponse>[] {
  return [
    {
      name: TEST,
      sortedBy: ({ started_at: started }) => Date.parse(started),
      cell: ({ test, started_at: started }) => (
        <button
          type="button"
          className="block cursor-pointer font-medium hover:text-accent"
          onClick={() => {
            onOpen(test);
          }}
        >
          {momentText(started)}
        </button>
      ),
    },
    { name: "Length", sortedBy: ({ seconds }) => seconds, cell: ({ seconds }) => durationText(seconds) },
    { name: "Speed", sortedBy: ({ speed }) => speed, cell: ({ speed }) => `${String(Math.round(speed))} wpm` },
    {
      name: "Accuracy",
      sortedBy: ({ accuracy }) => accuracy,
      cell: ({ accuracy }) => `${String(Math.round(accuracy))} %`,
    },
    { name: "Mistakes", sortedBy: ({ mistakes }) => mistakes, cell: ({ mistakes }) => mistakes },
    {
      name: "Left wrong",
      sortedBy: ({ left }) => left,
      cell: ({ left }) => <span className={left > 0 ? "text-danger" : ""}>{left}</span>,
    },
  ];
}

interface TestHistoryProps {
  readonly tests: TestListResponse;
  /** Opens the review of a test by its id. */
  readonly onOpen: (test: string) => void;
}

/** What corrections cost in the tests of a period, and every one of these tests. */
export function TestHistory({ tests, onOpen }: TestHistoryProps) {
  const { corrections, count, rows } = tests;
  const cut = cutText("newest", count);
  return (
    <>
      <CorrectionNumbers corrections={corrections} hasShares />
      <div className="flex flex-col gap-3">
        <SortedTable
          label="Tests"
          columns={columnsOf(onOpen)}
          rows={rows}
          keyOf={({ test }) => test}
          first={NEWEST_FIRST}
        />
        {cut !== undefined && <p className="text-small text-text-muted">{cut}</p>}
        <p className="text-small text-text-muted">Click a test to see every mistake and correction in it.</p>
      </div>
    </>
  );
}
