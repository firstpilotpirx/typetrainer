import type { ReviewedMistakeResponse } from "../../../shared/api";
import { letterNames } from "../../../shared/letter-name";
import { type Column, SortedTable } from "../../../shared/ui/sorted-table";
import { markedWord } from "../model";

const LETTERS = "font-code text-tile font-semibold";

type NumberedMistake = ReviewedMistakeResponse & { readonly number: number };

const lookOf = ({ corrected }: NumberedMistake) => (corrected ? "text-accent" : "text-danger");

function Word(mistake: NumberedMistake) {
  const [before, marked, after] = markedWord(mistake);
  return (
    <span className={LETTERS}>
      {before}
      <span className={lookOf(mistake)}>{marked}</span>
      {after}
    </span>
  );
}

function NeededAndTyped({ needed, typed }: NumberedMistake) {
  return (
    <span className={LETTERS}>
      {letterNames(needed)}
      <span className="ml-2 font-normal text-text-muted">→</span>
      <span className="ml-2 text-danger">{letterNames(typed)}</span>
    </span>
  );
}

const COLUMNS: readonly Column<NumberedMistake>[] = [
  { name: "Word", sortedBy: ({ word }) => word, cell: Word },
  { name: "Needed → typed", sortedBy: ({ needed, typed }) => `${needed} ${typed}`, cell: NeededAndTyped },
  { name: "Erased letters", sortedBy: ({ erased }) => erased, cell: ({ erased }) => erased },
  {
    name: "End",
    sortedBy: ({ corrected }) => Number(corrected),
    cell: (mistake) => (
      <span className={`font-medium ${lookOf(mistake)}`}>{mistake.corrected ? "Corrected" : "Left wrong"}</span>
    ),
  },
];

const TITLE = "Mistakes";

/** Every mistake of a test, in the order typed until the user sorts them. */
export function MistakeTable({ mistakes }: { readonly mistakes: readonly ReviewedMistakeResponse[] }) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-tile font-semibold">{TITLE}</h2>
      {mistakes.length === 0 ? (
        <p>No mistakes in this test.</p>
      ) : (
        <SortedTable
          label={TITLE}
          columns={COLUMNS}
          rows={mistakes.map((mistake, number) => ({ ...mistake, number }))}
          keyOf={({ number }) => number}
        />
      )}
    </section>
  );
}
