import { useAnswer } from "../../../shared/answer";
import type { CallOutcome } from "../../../shared/call-outcome";

export interface CountedAnswer<Value> {
  /** The last answer; it belongs to an older question until the next one comes. */
  readonly counted: Value | undefined;
  readonly hasFailed: boolean;
}

/** What the trainer counted, asked each time the view opens or its question changes. */
export function useCounted<Value>(isOpen: boolean, load: () => Promise<CallOutcome<Value>>): CountedAnswer<Value> {
  const { value, silent, trouble } = useAnswer(isOpen, load);
  return { counted: value, hasFailed: silent || trouble !== undefined };
}
