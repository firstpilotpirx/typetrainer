import { useEffect, useRef } from "react";
import type { useTyping } from "../features/typing-test";
import type { Clock } from "../shared/clock";

/** How long results or a review stay after the last touch. */
const READING_MS = 60_000;
/** What the user does on the page. */
const TOUCHES = ["keydown", "pointerdown", "pointermove", "wheel", "scroll"] as const;

interface NewVersionRule {
  readonly typing: ReturnType<typeof useTyping>;
  /** Results or a review are on the screen. */
  readonly reading: boolean;
  readonly clock: Clock;
  /** Keeps what the page shows over the reload. */
  readonly keep: () => void;
  readonly reload: () => void;
}

/** Loads the page again when another version of the trainer answers and nothing is typed or read. */
export function useNewVersion({ typing: { view, session }, reading, clock, keep, reload }: NewVersionRule): void {
  const touchedAt = useRef(0);
  const isLeaving = useRef(false);
  useEffect(() => {
    const listening = new AbortController();
    const touch = () => {
      touchedAt.current = clock.elapsed();
    };
    const options = { signal: listening.signal, capture: true, passive: true };
    for (const event of TOUCHES) globalThis.addEventListener(event, touch, options);
    return () => {
      listening.abort();
    };
  }, [clock]);
  useEffect(() => {
    if (reading) touchedAt.current = clock.elapsed();
  }, [reading, clock]);
  // Each answer to the question for the status draws the page anew, and this looks again.
  useEffect(() => {
    if (isLeaving.current || !view.outdated || view.silent || session.isBusy()) return;
    if (reading && clock.elapsed() - touchedAt.current < READING_MS) return;
    isLeaving.current = true;
    keep();
    reload();
  });
}
