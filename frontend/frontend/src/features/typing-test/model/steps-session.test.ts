import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { AddLineResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { open, press, settle, spots, STEP_LINE, stepLine } from "./fake-trainer";
import type { TypingSession } from "./typing-session";

const silent = { kind: "silent" } as const;
/** The places of a line, its end among them. */
const WIDTH = STEP_LINE.length + 1;
const ofAll = { of: "all" } as const;
const linesOf = (count: number, end = " ") =>
  Array.from({ length: count }, (_, at) => ({ start: at * WIDTH, letters: STEP_LINE + end }));

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

/** A session in practice of all mistakes. */
async function practise() {
  const opened = await open();
  opened.session.practise(ofAll);
  await settle();
  return opened;
}

function type(session: TypingSession, letters: string) {
  for (const letter of letters) session.press(press(letter));
}

const typeLine = (session: TypingSession, end = " ") => {
  type(session, STEP_LINE);
  session.press(press(end));
};

/** Holds the answer to the next wish for a line until the returned function is called. */
function holdLine({ calls }: Awaited<ReturnType<typeof open>>) {
  let answer: (outcome: CallOutcome<AddLineResponse>) => void = vi.fn();
  calls.addLine.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  return async () => {
    answer({ kind: "done", value: { line: stepLine(3) } });
    await settle();
  };
}

it("Lines ahead", async () => {
  const { calls, session } = await practise();
  expect(session.getView().test?.lines).toEqual(linesOf(3));
  typeLine(session);
  await settle();
  typeLine(session);
  await settle();
  expect(session.getView().test?.lines).toEqual(linesOf(5));

  typeLine(session);

  expect(session.getView().test?.cursor).toBe(3 * WIDTH);
  expect(session.getView().test?.lookOf(3 * WIDTH)).toBe("current");
  await settle();
  expect(session.getView().test?.lines).toEqual(linesOf(6));
  expect(calls.addLine.mock.calls).toEqual([
    ["t2", 3],
    ["t2", 4],
    ["t2", 5],
  ]);
});

it("the trainer gets the keys of a line before it is asked for the next one", async () => {
  const { calls, session } = await practise();
  typeLine(session);
  await settle();

  const lines = [stepLine(0), stepLine(1), stepLine(2)];
  const words = lines.flatMap((line) => line.words);
  const start: unknown = expect.objectContaining({ seconds: 300, words, steps: { spots, lines } });
  const keys: unknown = expect.arrayContaining([expect.objectContaining({ typed: " ", word: 1, position: 2 })]);
  expect(calls.recordKeys).toHaveBeenCalledExactlyOnceWith("t2", { start, keys }, false);
  expect(calls.recordKeys).toHaveBeenCalledBefore(calls.addLine);
});

it("a line that is added leaves the cursor and the typed letters where they are", async () => {
  const opened = await practise();
  const { session } = opened;
  const answer = holdLine(opened);
  typeLine(session);
  type(session, "bx");
  await answer();

  const { test } = session.getView();
  expect(test).toMatchObject({ lines: linesOf(4), cursor: WIDTH + 2 });
  expect([0, 1, 2].map((at) => test?.lookOf(WIDTH + at))).toEqual(["right", "wrong", "current"]);
});

it("asks for one line at a time and forgets no line that ended meanwhile", async () => {
  const opened = await practise();
  const { calls, session } = opened;
  const answer = holdLine(opened);
  for (let line = 0; line < 3; line += 1) typeLine(session);
  await settle();
  expect(calls.addLine).toHaveBeenCalledOnce();

  await answer();

  expect(calls.addLine.mock.calls.map(([, have]) => have)).toEqual([3, 4, 5]);
  expect(session.getView().test).toMatchObject({ lines: linesOf(6), cursor: 3 * WIDTH });
});

it("Trainer stops during practice", async () => {
  const { calls, session } = await practise();
  calls.recordKeys.mockResolvedValueOnce(silent).mockResolvedValueOnce(silent);
  calls.addLine.mockResolvedValueOnce(silent);
  for (let line = 0; line < 3; line += 1) typeLine(session);
  await settle();
  expect(calls.addLine).not.toHaveBeenCalled();
  expect(session.getView()).toMatchObject({ silent: true, test: { lines: linesOf(3), cursor: 3 * WIDTH } });

  await vi.advanceTimersByTimeAsync(3000);

  expect(calls.addLine.mock.calls.map(([, have]) => have)).toEqual([3, 3, 4, 5]);
  expect(session.getView()).toMatchObject({ silent: false, test: { lines: linesOf(6), cursor: 3 * WIDTH } });
  typeLine(session);
  expect(session.getView().test?.cursor).toBe(4 * WIDTH);
});

it("a line ended again after Backspace asks for no other line", async () => {
  const { calls, session } = await practise();
  typeLine(session);
  await settle();

  session.press(press("Backspace"));
  session.press(press(" "));
  await settle();

  expect(calls.addLine).toHaveBeenCalledOnce();
});

it("a line ends with Enter and stays the line of the trainer", async () => {
  const { calls, session } = await practise();
  session.chooseEnterAtLineEnd(true);
  expect(session.getView().test?.lines).toEqual(linesOf(3, "↵"));

  typeLine(session, "Enter");
  await settle();

  expect(session.getView().test).toMatchObject({ lines: linesOf(4, "↵"), cursor: WIDTH });
  expect(session.getView().test?.lookOf(WIDTH - 1)).toBe("right");
  expect(calls.addLine).toHaveBeenCalledExactlyOnceWith("t2", 3);
});

it.each([
  { again: false, asked: 1 },
  { again: true, asked: 3 },
])("a refused line is asked for again only when that may help: $again", async ({ again, asked }) => {
  const { calls, session } = await practise();
  calls.addLine.mockResolvedValue({ kind: "refused", message: "the disk is full", again });
  typeLine(session);
  await settle();
  expect(session.getView().trouble).toBe("the disk is full");
  await vi.advanceTimersByTimeAsync(2000);
  expect(calls.addLine).toHaveBeenCalledTimes(asked);

  type(session, "b");
  await vi.advanceTimersByTimeAsync(1000);

  expect(calls.recordKeys).toHaveBeenCalledTimes(2);
});

it("drops a line of a practice the user left", async () => {
  const opened = await practise();
  const { calls, session } = opened;
  const answer = holdLine(opened);
  typeLine(session);
  await settle();
  session.press(press("Tab"));
  await settle();

  await answer();

  expect(session.getView().test?.lines).toEqual(linesOf(3));
  expect(calls.addLine).toHaveBeenCalledOnce();
});

it("asks for no line after the end", async () => {
  const { calls, session } = await practise();
  typeLine(session);
  session.press(press("Escape"));
  await settle();

  expect(calls.finishTest).toHaveBeenCalledOnce();
  expect(calls.addLine).not.toHaveBeenCalled();
});

it("tells the mistake, the step and the last share of the line under the cursor", async () => {
  const { session } = await practise();
  const trained = [...spots];
  expect(session.getView().test?.steps).toEqual({ spots: trained, name: "b", step: "keys", lastRight: undefined });

  typeLine(session);
  await settle();

  expect(session.getView().test?.steps).toEqual({ spots: trained, name: "ob", step: "keys", lastRight: 97_000 });
});

it("Length of practice", async () => {
  const { calls, session } = await practise();
  expect(session.getView()).toMatchObject({ seconds: 300, test: { secondsLeft: 300, started: false } });
  session.chooseLength(120);
  await settle();
  session.start();
  await settle();
  expect(session.getView()).toMatchObject({ seconds: 60, test: { secondsLeft: 60 } });
  session.practise({ of: "letters" });
  await settle();

  expect(session.getView().seconds).toBe(120);
  expect(calls.startTest.mock.calls.map(([seconds]) => seconds)).toEqual([60, 60]);
  expect(calls.startSteps.mock.calls).toEqual([
    [300, ofAll],
    [120, ofAll],
    [120, { of: "letters" }],
  ]);
});

it("full practice has the length of a test", async () => {
  const { session } = await practise();
  session.start({ what: "letters", group: "all", chosen: [], capitals: false });

  expect(session.getView()).toMatchObject({ seconds: 60, steps: undefined });
});

it.each([ofAll, { spots: [spots[0]] }])("Practise again: asks with the same wish %o", async (wish) => {
  const { calls, session } = await open();
  session.practise(wish);
  await settle();
  typeLine(session);
  session.press(press("Escape"));
  await settle();
  expect(session.getView().steps).toEqual(wish);

  session.newTest();
  await settle();
  session.press(press("Tab"));
  await settle();

  expect(calls.startSteps.mock.calls).toEqual([
    [300, wish],
    [300, wish],
    [300, wish],
  ]);
  expect(calls.startTest).toHaveBeenCalledOnce();
});
