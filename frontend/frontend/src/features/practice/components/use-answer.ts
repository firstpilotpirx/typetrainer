import { useEffect, useState } from "react";
import type { CallOutcome } from "../../../shared/call-outcome";

const TRY_AGAIN_MS = 2000;

interface Answer<Value> {
  /** The last answer; nothing until the trainer gave one. */
  readonly value: Value | undefined;
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer refused. */
  readonly trouble: string | undefined;
}

/** What the trainer answers to `load`, asked each time the screen opens and again while it is silent. */
export function useAnswer<Value>(isOpen: boolean, load: () => Promise<CallOutcome<Value>>): Answer<Value> {
  const [value, setValue] = useState<Value>();
  const [silent, setSilent] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  useEffect(() => {
    if (!isOpen) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let left = false;
    const take = (outcome: CallOutcome<Value>) => {
      if (left) return;
      if (outcome.kind === "done") setValue(() => outcome.value);
      setSilent(outcome.kind === "silent");
      setTrouble(outcome.kind === "refused" ? outcome.message : undefined);
      if (outcome.kind === "silent") timer = setTimeout(ask, TRY_AGAIN_MS);
    };
    const ask = () => {
      void load().then(take);
    };
    ask();
    return () => {
      left = true;
      clearTimeout(timer);
      setSilent(false);
      setTrouble(undefined);
    };
  }, [isOpen, load]);
  return { value, silent, trouble };
}
