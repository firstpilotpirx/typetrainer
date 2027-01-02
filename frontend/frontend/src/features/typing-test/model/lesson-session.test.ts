import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { AddLineResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { open, press, results, settle, spots, STEP_LINE, stepLine, type, typeLine } from "./fake-trainer";
import type { LessonWish } from "./new-test";

const ofB = { what: "letters", items: ["b"], capitals: false } as const;
const homeRow = { what: "letters", mix: "home-row", capitals: true } as const;
const over: CallOutcome<AddLineResponse> = {
  kind: "done",
  value: { line: stepLine(2), last_right: 97_000, done: true },
};

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

async function learn(wish: LessonWish = ofB) {
  const opened = await open();
  opened.session.learn(wish);
  await settle();
  return opened;
}

/** The next line comes only when the returned function is called. */
function holdLine({ addLine }: Awaited<ReturnType<typeof open>>["calls"]) {
  const { promise, resolve } = Promise.withResolvers<CallOutcome<AddLineResponse>>();
  addLine.mockReturnValueOnce(promise);
  return resolve;
}

it("Lesson of a letter: it is asked for and grows line by line", async () => {
  const { calls, session } = await learn();
  expect(calls.startLesson.mock.calls).toEqual([[{ ...ofB, layout: "qwerty" }]]);
  expect(session.getView()).toMatchObject({ lesson: ofB, steps: undefined, resting: false });
  expect(session.getView().test).toMatchObject({
    secondsPassed: 0,
    started: false,
    steps: { name: "b", step: "keys" },
  });

  typeLine(session);
  await settle();

  expect(session.getView().test?.lines).toHaveLength(4);
  expect(session.getView().test?.steps).toMatchObject({ name: "ob", lastRight: 97_000 });
});

it("Last step passed: the lesson ends at the time of its last key", async () => {
  const { calls, session } = await learn();
  const answer = holdLine(calls);
  type(session, "b");
  await vi.advanceTimersByTimeAsync(700);
  typeLine(session);
  await vi.advanceTimersByTimeAsync(300);
  // Typed ahead while the trainer counts the line.
  type(session, "b");
  await vi.advanceTimersByTimeAsync(5000);

  answer(over);
  await settle();

  expect(calls.finishTest).toHaveBeenCalledExactlyOnceWith("t2", { ended: "stopped", elapsed_ms: 1000 });
  expect(calls.addLine).toHaveBeenCalledOnce();
  expect(session.getView()).toMatchObject({ test: undefined, results, finished: "t2", lesson: ofB });
});

it("an end the user made first stays", async () => {
  const { calls, session } = await learn();
  const answer = holdLine(calls);
  typeLine(session);
  await vi.advanceTimersByTimeAsync(2000);
  session.press(press("Escape"));

  answer(over);
  await settle();

  expect(calls.finishTest).toHaveBeenCalledExactlyOnceWith("t2", { ended: "stopped", elapsed_ms: 2000 });
});

it("Stopped lesson", async () => {
  const { calls, session } = await learn();
  typeLine(session);
  await settle();
  session.press(press("Escape"));
  await settle();

  expect(calls.finishTest).toHaveBeenCalledOnce();
  expect(session.getView()).toMatchObject({ results, lesson: ofB });
});

it("Time of a lesson", async () => {
  const { session } = await learn();
  type(session, "b");
  await vi.advanceTimersByTimeAsync(70_000);

  expect(session.getView().test).toMatchObject({ started: true, secondsPassed: 70 });
  session.start();
  await settle();
  expect(session.getView().test?.secondsPassed).toBeUndefined();
});

it.each([ofB, homeRow])("Again: the same lesson %o from its first step", async (wish) => {
  const { calls, session } = await learn(wish);
  typeLine(session);
  session.press(press("Escape"));
  await settle();

  session.newTest();
  await settle();
  expect(session.getView().test?.cursor).toBe(0);
  session.press(press("Tab"));
  await settle();

  const asked = [{ ...wish, layout: "qwerty" }];
  expect(calls.startLesson.mock.calls).toEqual([asked, asked, asked]);
  expect(calls.startSteps).not.toHaveBeenCalled();
});

it("Trainer started again before a lesson is typed: it learns that it is one", async () => {
  const { calls, session } = await learn(homeRow);
  calls.recordKeys.mockResolvedValueOnce({ kind: "silent" });
  type(session, STEP_LINE);
  await vi.advanceTimersByTimeAsync(2000);

  const lesson = { capitals: true, mix: "home-row" };
  const steps = { spots: [...spots], lines: [0, 1, 2].map(stepLine), lesson, layout: "qwerty" };
  const start: unknown = expect.objectContaining({ seconds: 3600, steps });
  expect(calls.recordKeys).toHaveBeenCalledTimes(2);
  expect(calls.recordKeys).toHaveBeenLastCalledWith("t2", expect.objectContaining({ start }), false);
});

it("practice of mistakes after a lesson is no lesson", async () => {
  const { calls, session } = await learn();
  session.practise({ of: "all" });
  await settle();

  expect(session.getView().lesson).toBeUndefined();
  expect(session.getView().test).toMatchObject({ secondsLeft: 300, secondsPassed: undefined });
  expect(calls.startSteps).toHaveBeenCalledOnce();
});

it("Recorded layout: a lesson is asked for in the chosen layout and sent back with it", async () => {
  const { calls, session } = await open();
  session.chooseKeyboard({ layout: "colemak" });
  session.learn(ofB);
  await settle();
  type(session, "b");
  session.press(press("Escape"));
  await settle();

  expect(calls.startLesson).toHaveBeenCalledExactlyOnceWith({ ...ofB, layout: "colemak" });
  const steps: unknown = expect.objectContaining({ layout: "colemak" });
  const start: unknown = expect.objectContaining({ steps });
  expect(calls.recordKeys).toHaveBeenLastCalledWith("t2", expect.objectContaining({ start }), false);
});
