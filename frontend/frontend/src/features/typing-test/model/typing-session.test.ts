import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ResultsResponse, StartTimedTestResponse } from "../../../shared/api";
import { type Clock, systemClock } from "../../../shared/clock";
import type { CallOutcome } from "./call-outcome";
import type { KeyPress } from "./key-name";
import { TypingSession } from "./typing-session";

const results: ResultsResponse = { speed: 40, accuracy: 90, consistency: 80, speed_by_time: [] };
/** Runs with the made-up timers of the tests. */
const clock: Clock = { elapsed: systemClock.elapsed, dateTime: () => "2026-01-31T12:00:00.000+00:00" };
const silent = { kind: "silent" } as const;

function fakeCalls() {
  let tests = 0;
  const done: CallOutcome<undefined> = { kind: "done", value: undefined };
  return {
    startTest: vi.fn((seconds: number): Promise<CallOutcome<StartTimedTestResponse>> => {
      tests += 1;
      return Promise.resolve({ kind: "done", value: { id: `t${String(tests)}`, seconds, words: ["their", "a"] } });
    }),
    recordKeys: vi.fn(() => Promise.resolve<CallOutcome<undefined>>(done)),
    finishTest: vi.fn(() => Promise.resolve<CallOutcome<ResultsResponse>>({ kind: "done", value: results })),
    checkTrainer: vi.fn(() => Promise.resolve<CallOutcome<undefined>>(done)),
  };
}

const press = (key: string, change: Partial<KeyPress> = {}): KeyPress => ({
  key,
  code: `Key${key}`,
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  repeat: false,
  isComposing: false,
  ...change,
});

const settle = () => vi.advanceTimersByTimeAsync(0);

async function open() {
  const calls = fakeCalls();
  const session = new TypingSession(calls, clock);
  const close = session.open();
  await settle();
  return { calls, session, close };
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it("opens on a new test of 60 seconds whose clock waits", async () => {
  const { session } = await open();
  await vi.advanceTimersByTimeAsync(30_000);

  expect(session.getView()).toMatchObject({
    seconds: 60,
    silent: false,
    test: { text: "their a", cursor: 0, started: false, secondsLeft: 60 },
  });
});

it("tells its listeners about a change until they leave", async () => {
  const { session } = await open();
  const listener = vi.fn();
  const leave = session.subscribe(listener);
  session.press(press("t"));
  leave();
  session.press(press("h"));

  expect(listener).toHaveBeenCalledOnce();
});

it("takes letters, spaces, Backspace and Tab from the browser, nothing else", async () => {
  const { session } = await open();
  const taken = [
    press(" "),
    press("t", { repeat: true }),
    press("Backspace"),
    press("Shift"),
    press("c", { metaKey: true }),
    press("Enter"),
    press("Tab", { ctrlKey: true }),
    press("Tab"),
  ].map((key) => session.press(key));

  expect(taken).toEqual([true, true, true, false, false, false, false, true]);
});

it("a held Tab gives only one new test", async () => {
  const { calls, session } = await open();

  expect(session.press(press("Tab", { repeat: true }))).toBe(true);

  expect(calls.startTest).toHaveBeenCalledOnce();
});

it("records nothing before the first letter and no letter after the last one", async () => {
  const letters = ["t", "h", "e", "i", "r", " ", "a", " "];
  const { calls, session } = await open();
  session.release(press("Enter"));
  for (const key of letters) session.press(press(key));
  session.press(press("x"));
  session.press(press("Shift"));
  await vi.advanceTimersByTimeAsync(1000);

  const { lastCall } = calls.recordKeys.mock;
  const typed = [...letters, "Shift"].map((name): unknown => expect.objectContaining({ typed: name }));
  expect(lastCall).toEqual(["t1", expect.objectContaining({ keys: typed }), false]);
});

it("shows only the test of the last wish", async () => {
  const { calls, session } = await open();
  session.chooseLength(120);
  session.chooseLength(60);
  await settle();
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(1000);

  expect(session.getView().test).toMatchObject({ secondsLeft: 59 });
  expect(calls.recordKeys).toHaveBeenCalledExactlyOnceWith("t3", expect.anything(), false);
});

it("starts with the first letter and records from it on", async () => {
  const { calls, session } = await open();
  session.press(press("Shift"));
  await vi.advanceTimersByTimeAsync(5000);
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(80);
  session.release(press("t"));
  session.release(press("Shift"));
  session.press(press("t", { repeat: true }));
  await vi.advanceTimersByTimeAsync(1000);

  expect(calls.recordKeys).toHaveBeenCalledExactlyOnceWith(
    "t1",
    {
      start: { seconds: 60, words: ["their", "a"], started_at: "2026-01-31T12:00:00.000+00:00" },
      keys: [
        { seq: 0, kind: "press", at_ms: 0, expected: "t", typed: "t", word: 0, position: 0, correction: false },
        { seq: 1, kind: "release", at_ms: 80, expected: "t", typed: "t", word: 0, position: 0, correction: false },
        { seq: 2, kind: "release", at_ms: 80, expected: "h", typed: "Shift", word: 0, position: 1, correction: false },
      ],
    },
    false,
  );
});

it("Backspace names the place it empties, and the letter typed again is a correction", async () => {
  const { calls, session } = await open();
  for (const key of ["t", "x", "Backspace", "h"]) session.press(press(key));
  await vi.advanceTimersByTimeAsync(1000);

  expect(calls.recordKeys).toHaveBeenCalledWith(
    "t1",
    expect.objectContaining({
      keys: [
        expect.objectContaining({ typed: "t", position: 0, correction: false }),
        expect.objectContaining({ typed: "x", position: 1, correction: false }),
        expect.objectContaining({ typed: "Backspace", expected: "h", position: 1, correction: false }),
        expect.objectContaining({ typed: "h", position: 1, correction: true }),
      ],
    }),
    false,
  );
});

it("ends when the time is over and shows the results", async () => {
  const { calls, session } = await open();
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(59_000);
  expect(session.getView().test).toMatchObject({ secondsLeft: 1, started: true });
  await vi.advanceTimersByTimeAsync(1000);

  expect(calls.finishTest).toHaveBeenCalledExactlyOnceWith("t1", { ended: "time", elapsed_ms: 60_000 });
  expect(session.getView()).toMatchObject({ results, test: undefined });
  expect(session.press(press("x"))).toBe(false);
});

it("records no key after the end, even when the clock was slow to tell", async () => {
  const { calls, session, close } = await open();
  session.press(press("t"));
  close();
  await vi.advanceTimersByTimeAsync(60_001);
  session.press(press("h"));
  await settle();

  expect(calls.recordKeys).toHaveBeenCalledOnce();
  expect(calls.finishTest).toHaveBeenCalledExactlyOnceWith("t1", { ended: "time", elapsed_ms: 60_000 });
});

it("Escape ends a test that was begun and leaves a new one alone", async () => {
  const { calls, session } = await open();
  session.press(press("Escape"));
  await settle();
  expect(calls.finishTest).not.toHaveBeenCalled();
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(1500);
  session.press(press("Escape"));
  session.press(press("Escape"));
  await settle();

  expect(calls.finishTest).toHaveBeenCalledExactlyOnceWith("t1", { ended: "stopped", elapsed_ms: 1500 });
});

it("Tab gives another test, sends the keys of the left one and drops its results", async () => {
  const { calls, session } = await open();
  session.press(press("t"));
  session.press(press("Tab"));
  await settle();

  expect(calls.recordKeys).toHaveBeenCalledOnce();
  expect(calls.finishTest).not.toHaveBeenCalled();
  expect(session.getView().test).toMatchObject({ cursor: 0, started: false });

  let answer: (outcome: CallOutcome<ResultsResponse>) => void = vi.fn();
  calls.finishTest.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  session.press(press("t"));
  session.press(press("Escape"));
  await settle();
  session.press(press("Tab"));
  await settle();
  answer({ kind: "done", value: results });
  await settle();

  expect(session.getView().results).toBeUndefined();
  expect(session.getView().test).toMatchObject({ cursor: 0 });
});

it("the chosen length holds for the next tests", async () => {
  const { calls, session } = await open();
  session.chooseLength(120);
  await settle();
  session.press(press("Tab"));
  await settle();

  expect(calls.startTest.mock.calls).toEqual([[60], [120], [120]]);
  expect(session.getView()).toMatchObject({ seconds: 120, test: { secondsLeft: 120 } });
});

it("tells that the trainer is silent, goes on typing and sends the keys when it is back", async () => {
  const { calls, session } = await open();
  calls.checkTrainer.mockResolvedValue(silent);
  calls.recordKeys.mockResolvedValue(silent);
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(2000);
  session.press(press("h"));
  expect(session.getView()).toMatchObject({ silent: true, test: { cursor: 2 } });

  calls.checkTrainer.mockResolvedValue({ kind: "done", value: undefined });
  calls.recordKeys.mockResolvedValue({ kind: "done", value: undefined });
  await vi.advanceTimersByTimeAsync(2000);

  expect(session.getView().silent).toBe(false);
  const { lastCall } = calls.recordKeys.mock;
  expect(lastCall).toMatchObject(["t1", { keys: [{ seq: 0 }, { seq: 1 }] }, false]);
});

it("loads the test it could not get as soon as the trainer answers", async () => {
  const calls = fakeCalls();
  calls.startTest.mockResolvedValueOnce(silent);
  const session = new TypingSession(calls, clock);
  session.open();
  await settle();
  expect(session.getView()).toMatchObject({ silent: true, test: undefined });

  await vi.advanceTimersByTimeAsync(2000);

  expect(session.getView()).toMatchObject({ silent: false, test: { cursor: 0 } });
});

it("tells why the trainer refused and forgets it when a call works again", async () => {
  const { calls, session } = await open();
  calls.recordKeys.mockResolvedValueOnce({ kind: "refused", message: "the disk is full", again: true });
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(1000);
  expect(session.getView().trouble).toBe("the disk is full");

  await vi.advanceTimersByTimeAsync(1000);

  expect(session.getView().trouble).toBeUndefined();
});

it("sends the keys at once when the page is hidden", async () => {
  const { calls, session } = await open();
  session.press(press("t"));
  session.hide();

  expect(calls.recordKeys).toHaveBeenCalledExactlyOnceWith("t1", expect.anything(), true);
});

it("is quiet after it is closed", async () => {
  const { calls, close } = await open();
  close();
  await vi.advanceTimersByTimeAsync(10_000);

  expect(calls.checkTrainer).not.toHaveBeenCalled();
});
