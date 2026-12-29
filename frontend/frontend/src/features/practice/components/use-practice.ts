import { useEffect, useState } from "react";
import type { PracticeResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { loadPractice } from "../data";
import { FIRST_CHOICE, type PracticeChoice } from "../model";

const TRY_AGAIN_MS = 2000;

interface Practice {
  readonly choice: PracticeChoice;
  readonly setChoice: (choice: PracticeChoice) => void;
  /** What can be chosen; nothing until the trainer told it. */
  readonly groups: PracticeResponse | undefined;
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer did not tell it. */
  readonly trouble: string | undefined;
}

/** The choice of practice, kept while the page is open; the groups are asked for each time the choice opens. */
export function usePractice(isOpen: boolean): Practice {
  const [choice, setChoice] = useState(FIRST_CHOICE);
  const [groups, setGroups] = useState<PracticeResponse>();
  const [silent, setSilent] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  useEffect(() => {
    if (!isOpen) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let left = false;
    const take = (outcome: CallOutcome<PracticeResponse>) => {
      if (left) return;
      if (outcome.kind === "done") setGroups(outcome.value);
      setSilent(outcome.kind === "silent");
      setTrouble(outcome.kind === "refused" ? outcome.message : undefined);
      if (outcome.kind === "silent") timer = setTimeout(load, TRY_AGAIN_MS);
    };
    const load = () => {
      void loadPractice().then(take);
    };
    load();
    return () => {
      left = true;
      clearTimeout(timer);
      setSilent(false);
      setTrouble(undefined);
    };
  }, [isOpen]);
  return { choice, setChoice, groups, silent, trouble };
}
