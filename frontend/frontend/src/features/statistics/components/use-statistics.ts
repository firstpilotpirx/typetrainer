import { useCallback, useState } from "react";
import { loadStatistics, loadTests } from "../data";
import { FIRST_CHOICE, type Measure, MEASURES, type Question, type StatisticsChoice } from "../model";
import { useCounted } from "./use-counted";
import { useWeakProgress } from "./use-weak-progress";

/** The statistics the user chose, `first` at the beginning, kept while the page is open and counted anew each time they open. */
export function useStatistics(isOpen: boolean, first: StatisticsChoice = FIRST_CHOICE) {
  const [view, setView] = useState(first.view);
  const [question, setQuestion] = useState<Question>({ period: first.period, of: first.of, spot: first.spot });
  const [measure, setMeasure] = useState<Measure>(MEASURES.find(({ label }) => label === first.measure) ?? MEASURES[0]);
  const { period, of } = question;
  const typing = useCounted(
    isOpen && view === "typing",
    useCallback(() => loadStatistics(question), [question]),
  );
  const weak = useWeakProgress(isOpen && view === "weak", period, first);
  const history = useCounted(
    isOpen && view === "history",
    useCallback(() => loadTests(period, of), [period, of]),
  );
  const choice: StatisticsChoice = {
    view,
    ...question,
    measure: measure.label,
    weakKind: weak.kind.what,
    weakSpot: weak.spot,
  };
  return { choice, view, setView, question, setQuestion, measure, setMeasure, typing, weak, history };
}

/** What the user wants to see and what the trainer counted for each view. */
export type Statistics = Readonly<ReturnType<typeof useStatistics>>;
