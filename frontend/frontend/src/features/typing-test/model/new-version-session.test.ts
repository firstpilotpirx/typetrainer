import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { clock, fakeCalls, NO_CHOICES, open, press, settle } from "./fake-trainer";
import type { TypingStart } from "./typing-start";
import { TypingSession } from "./typing-session";

const silent = { kind: "silent" } as const;
const CHECK_MS = 2000;
const answering = (version: string) => ({ kind: "done", value: version }) as const;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it("is outdated when another version answers than the first one", async () => {
  const { calls, session } = await open();
  calls.checkTrainer.mockResolvedValue(answering("0.1.0"));
  await vi.advanceTimersByTimeAsync(CHECK_MS);
  expect(session.getView().outdated).toBe(false);

  calls.checkTrainer.mockResolvedValue(answering("0.2.0"));
  await vi.advanceTimersByTimeAsync(CHECK_MS);

  expect(session.getView().outdated).toBe(true);
});

it("is not outdated by the same version after a stop, nor by an answer it does not understand", async () => {
  const { calls, session } = await open();
  await vi.advanceTimersByTimeAsync(CHECK_MS);
  calls.checkTrainer.mockResolvedValueOnce(silent);
  calls.checkTrainer.mockResolvedValueOnce({ kind: "refused", message: "what?", again: false });
  await vi.advanceTimersByTimeAsync(3 * CHECK_MS);

  expect(calls.checkTrainer).toHaveBeenCalledTimes(4);
  expect(session.getView()).toMatchObject({ outdated: false, silent: false });
});

it("is busy from the first letter until the results come", async () => {
  const { calls, session } = await open();
  expect(session.isBusy()).toBe(false);
  session.press(press("t"));
  await vi.advanceTimersByTimeAsync(CHECK_MS);
  expect(session.isBusy()).toBe(true);

  calls.finishTest.mockResolvedValueOnce(silent);
  session.press(press("Escape"));
  await settle();
  expect(session.isBusy()).toBe(true);
  await vi.advanceTimersByTimeAsync(CHECK_MS);

  expect(session.getView().results).toBeDefined();
  expect(session.isBusy()).toBe(false);
});

it("is busy while the keys of a left test are not with the trainer", async () => {
  const { calls, session } = await open();
  calls.recordKeys.mockResolvedValueOnce(silent);
  session.press(press("t"));
  session.rest();
  await settle();
  expect(session.isBusy()).toBe(true);

  await vi.advanceTimersByTimeAsync(CHECK_MS);

  expect(session.isBusy()).toBe(false);
});

it("is busy while the trainer did not get a choice", async () => {
  const { calls, session } = await open();
  calls.keepPageSettings.mockResolvedValueOnce(silent);
  session.chooseEnterAtLineEnd(true);
  await settle();
  expect(session.isBusy()).toBe(true);

  await vi.advanceTimersByTimeAsync(CHECK_MS);

  expect(session.isBusy()).toBe(false);
});

const lengths = { test: 120, steps: 90 };
const lesson = { what: "letters", items: ["b"], capitals: true } as const;
const steps = { of: "letters" } as const;

/** A session that goes on from `start`. */
async function openFrom(start: TypingStart) {
  const calls = fakeCalls();
  const { layout = "qwerty" } = start;
  calls.loadPageSettings.mockResolvedValueOnce({ kind: "done", value: { ...NO_CHOICES, layout } });
  const session = new TypingSession(calls, clock, start);
  session.open();
  await settle();
  return { calls, session };
}

it("begins with the kept lesson", async () => {
  const { calls, session } = await openFrom({ lesson, resting: false, lengths, layout: "colemak" });

  expect(calls.startLesson).toHaveBeenCalledExactlyOnceWith({ ...lesson, layout: "colemak" });
  expect(calls.startTest).not.toHaveBeenCalled();
  expect(session.toStart()).toEqual({ lesson, resting: false, lengths, layout: "colemak" });
});

it("begins with the kept practice and its length", async () => {
  const { calls, session } = await openFrom({ steps, resting: false, lengths });

  expect(calls.startSteps).toHaveBeenCalledExactlyOnceWith(90, { ...steps, layout: "qwerty" });
  expect(session.getView().seconds).toBe(90);
});

it("rests where the user rested, and the next test has the kept length", async () => {
  const { calls, session } = await openFrom({ resting: true, lengths });
  expect(session.getView()).toMatchObject({ resting: true, test: undefined });
  expect(calls.startTest).not.toHaveBeenCalled();

  session.start();
  await settle();

  expect(calls.startTest).toHaveBeenCalledExactlyOnceWith(120);
});

it("tells what to begin with the next time", async () => {
  const { session } = await open();
  session.chooseLength(30);
  session.practise(steps);
  session.chooseLength(90);

  expect(session.toStart()).toEqual({ steps, resting: false, lengths: { test: 30, steps: 90 }, layout: "qwerty" });
});
