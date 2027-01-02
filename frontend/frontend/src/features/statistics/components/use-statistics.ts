import { useCallback, useState } from "react";
import { loadStatistics, loadTests } from "../data";
import { FIRST_QUESTION, type Measure, MEASURES, type View } from "../model";
import { useCounted } from "./use-counted";
import { useWeakProgress } from "./use-weak-progress";

/** The statistics the user chose, kept while the page is open and counted anew each time they open. */
export function useStatistics(isOpen: boolean) {
  const [view, setView] = useState<View>("typing");
  const [question, setQuestion] = useState(FIRST_QUESTION);
  const [measure, setMeasure] = useState<Measure>(MEASURES[0]);
  const { period, of } = question;
  const typing = useCounted(
    isOpen && view === "typing",
    useCallback(() => loadStatistics(question), [question]),
  );
  const weak = useWeakProgress(isOpen && view === "weak", period);
  const history = useCounted(
    isOpen && view === "history",
    useCallback(() => loadTests(period, of), [period, of]),
  );
  return { view, setView, question, setQuestion, measure, setMeasure, typing, weak, history };
}

/** What the user wants to see and what the trainer counted for each view. */
export type Statistics = Readonly<ReturnType<typeof useStatistics>>;
