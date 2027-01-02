import { vi } from "vitest";
import type { LadderLineResponse, ResultsResponse } from "../../../shared/api";
import { type Clock, systemClock } from "../../../shared/clock";
import type { CallOutcome } from "../../../shared/call-outcome";
import type { KeyPress } from "./key-name";
import type { KeptChoices, TrainerCalls } from "./trainer-calls";
import { TypingSession } from "./typing-session";

export const results: ResultsResponse = { speed: 40, accuracy: 90, consistency: 80, speed_by_time: [] };
/** Runs with the made-up timers of the tests. */
export const clock: Clock = { elapsed: systemClock.elapsed, dateTime: () => "2026-01-31T12:00:00.000+00:00" };

/** What the trainer keeps while the user chose nothing. */
export const NO_CHOICES: KeptChoices = {
  enter_at_line_end: false,
  keyboard: "standard",
  layout: "qwerty",
  keyboard_in_lessons: false,
  keyboard_in_tests: false,
};

/** The letters of every line of practice by steps, without its end. */
export const STEP_LINE = "bb nn";
export const spots = [
  { what: "letters", name: "b" },
  { what: "combinations", name: "ob" },
] as const;

/** A line of practice by steps by its number; the mistakes take turns. */
export const stepLine = (at: number): LadderLineResponse => ({
  ...(at % 2 === 0 ? spots[0] : spots[1]),
  step: "keys",
  words: STEP_LINE.split(" "),
});

/** A trainer that takes every key, gives tests of these words and keeps whether a line ends with Enter. */
export function fakeCalls(words: readonly string[] = ["their", "a"], enterAtLineEnd = false) {
  let tests = 0;
  const nextId = () => {
    tests += 1;
    return `t${String(tests)}`;
  };
  const done: CallOutcome<undefined> = { kind: "done", value: undefined };
  return {
    startTest: vi.fn<TrainerCalls["startTest"]>((seconds) =>
      Promise.resolve({ kind: "done", value: { id: nextId(), seconds, words: [...words] } }),
    ),
    startSteps: vi.fn<TrainerCalls["startSteps"]>((seconds, { layout }) => {
      const lines = [stepLine(0), stepLine(1), stepLine(2)];
      return Promise.resolve({ kind: "done", value: { id: nextId(), seconds, spots: [...spots], lines, layout } });
    }),
    startLesson: vi.fn<TrainerCalls["startLesson"]>((wish) => {
      const lines = [stepLine(0), stepLine(1), stepLine(2)];
      const lesson = { capitals: wish.capitals, ...("mix" in wish && { mix: wish.mix }) };
      return Promise.resolve({
        kind: "done",
        value: { id: nextId(), seconds: 3600, spots: [...spots], lines, lesson, layout: wish.layout },
      });
    }),
    addLine: vi.fn<TrainerCalls["addLine"]>((_, have) =>
      Promise.resolve({ kind: "done", value: { line: stepLine(have), last_right: 97_000 } }),
    ),
    recordKeys: vi.fn(() => Promise.resolve<CallOutcome<undefined>>(done)),
    finishTest: vi.fn(() => Promise.resolve<CallOutcome<ResultsResponse>>({ kind: "done", value: results })),
    checkTrainer: vi.fn(() => Promise.resolve<CallOutcome<string>>({ kind: "done", value: "0.1.0" })),
    loadPageSettings: vi.fn<TrainerCalls["loadPageSettings"]>(() =>
      Promise.resolve({
        kind: "done",
        value: { ...NO_CHOICES, enter_at_line_end: enterAtLineEnd },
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

/** Types some letters. */
export function type(session: TypingSession, letters: string) {
  for (const letter of letters) session.press(press(letter));
}

/** Types a line of practice by steps to its end. */
export function typeLine(session: TypingSession, end = " ") {
  type(session, STEP_LINE);
  session.press(press(end));
}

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
