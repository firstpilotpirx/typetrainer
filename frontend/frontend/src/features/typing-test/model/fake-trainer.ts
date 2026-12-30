import { vi } from "vitest";
import type { ResultsResponse } from "../../../shared/api";
import { type Clock, systemClock } from "../../../shared/clock";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { KeyPress } from "./key-name";
import type { TrainerCalls } from "./trainer-calls";
import { TypingSession } from "./typing-session";

export const results: ResultsResponse = { speed: 40, accuracy: 90, consistency: 80, speed_by_time: [] };
/** Runs with the made-up timers of the tests. */
export const clock: Clock = { elapsed: systemClock.elapsed, dateTime: () => "2026-01-31T12:00:00.000+00:00" };

/** A trainer that takes every key, gives tests of these words and keeps whether a line ends with Enter. */
export function fakeCalls(words: readonly string[] = ["their", "a"], enterAtLineEnd = false) {
  let tests = 0;
  const done: CallOutcome<undefined> = { kind: "done", value: undefined };
  return {
    startTest: vi.fn<TrainerCalls["startTest"]>((seconds) => {
      tests += 1;
      return Promise.resolve({ kind: "done", value: { id: `t${String(tests)}`, seconds, words: [...words] } });
    }),
    recordKeys: vi.fn(() => Promise.resolve<CallOutcome<undefined>>(done)),
    finishTest: vi.fn(() => Promise.resolve<CallOutcome<ResultsResponse>>({ kind: "done", value: results })),
    checkTrainer: vi.fn(() => Promise.resolve<CallOutcome<undefined>>(done)),
    loadPageSettings: vi.fn<TrainerCalls["loadPageSettings"]>(() =>
      Promise.resolve({
        kind: "done",
        value: { enter_at_line_end: enterAtLineEnd, keyboard: "standard", layout: "qwerty" },
      }),
    ),
    keepPageSettings: vi.fn<TrainerCalls["keepPageSettings"]>(() => Promise.resolve(done)),
  };
}

/** A press of a key alone, unless `change` says more. */
export const press = (key: string, change: Partial<KeyPress> = {}): KeyPress => ({
  key,
  code: `Key${key}`,
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  repeat: false,
  isComposing: false,
  ...change,
});

/** Lets the answers of the trainer arrive. */
export const settle = () => vi.advanceTimersByTimeAsync(0);

/** A session with its first test. */
export async function open(words?: readonly string[], enterAtLineEnd?: boolean) {
  const calls = fakeCalls(words, enterAtLineEnd);
  const session = new TypingSession(calls, clock);
  const close = session.open();
  await settle();
  return { calls, session, close };
}
