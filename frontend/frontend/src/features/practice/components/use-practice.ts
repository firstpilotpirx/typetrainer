import { useState } from "react";
import type { MistakePracticeResponse, PracticeResponse } from "../../../shared/api";
import { loadMistakes, loadPractice } from "../data";
import { FIRST_CHOICE, type PracticeChoice } from "../model";
import { useAnswer } from "../../../shared/answer";

interface Practice {
  readonly choice: PracticeChoice;
  readonly setChoice: (choice: PracticeChoice) => void;
  /** What can be chosen; nothing until the trainer told it. */
  readonly groups: PracticeResponse | undefined;
  /** The worst mistakes of every kind; nothing until the trainer told them. */
  readonly mistakes: MistakePracticeResponse | undefined;
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer did not tell it. */
  readonly trouble: string | undefined;
}

/** The choice of practice, kept while the page is open; what it offers is asked for each time the choice opens. */
export function usePractice(isOpen: boolean): Practice {
  const [choice, setChoice] = useState(FIRST_CHOICE);
  const groups = useAnswer(isOpen, loadPractice);
  const mistakes = useAnswer(isOpen, loadMistakes);
  return {
    choice,
    setChoice,
    groups: groups.value,
    mistakes: mistakes.value,
    silent: groups.silent || mistakes.silent,
    trouble: groups.trouble ?? mistakes.trouble,
  };
}
