import { useCallback, useState } from "react";
import { useAnswer } from "../../../shared/answer";
import { loadStatistics } from "../data";
import { type Counted, FIRST_QUESTION, type Measure, MEASURES, type Question } from "../model";

export interface Statistics {
  /** What the user wants to see. */
  readonly question: Question;
  readonly setQuestion: (question: Question) => void;
  /** The number whose progress is shown. */
  readonly measure: Measure;
  readonly setMeasure: (measure: Measure) => void;
  /** The last answer; it belongs to an older question until the next one comes. */
  readonly counted: Counted | undefined;
  readonly hasFailed: boolean;
}

/** The statistics the user chose, kept while the page is open and counted anew each time they open. */
export function useStatistics(isOpen: boolean): Statistics {
  const [question, setQuestion] = useState(FIRST_QUESTION);
  const [measure, setMeasure] = useState<Measure>(MEASURES[0]);
  const load = useCallback(() => loadStatistics(question), [question]);
  const { value, silent, trouble } = useAnswer(isOpen, load);
  return { question, setQuestion, measure, setMeasure, counted: value, hasFailed: silent || trouble !== undefined };
}
