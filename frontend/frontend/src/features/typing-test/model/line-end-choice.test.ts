import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { CallOutcome } from "../../../shared/call-outcome";
import { fakeCalls, settle } from "./fake-trainer";
import { LineEndChoice } from "./line-end-choice";

const silent = { kind: "silent" } as const;
const done = { kind: "done", value: undefined } as const;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

function begin(kept = true) {
  const calls = fakeCalls([], kept);
  const listener = { onChoice: vi.fn(), onOutcome: vi.fn() };
  return { calls, listener, choice: new LineEndChoice(calls, listener) };
}

const sent = ({ keepPageSettings }: ReturnType<typeof fakeCalls>) =>
  keepPageSettings.mock.calls.map(([{ enter_at_line_end: isEnter }]) => isEnter);

it("tells the kept choice once and tells nothing about the call", async () => {
  const { calls, listener, choice } = begin();
  choice.bringUpToDate();
  choice.bringUpToDate();
  await settle();
  choice.bringUpToDate();
  await settle();

  expect(calls.loadPageSettings).toHaveBeenCalledOnce();
  expect(listener.onChoice.mock.calls).toEqual([[true]]);
  expect(listener.onOutcome).not.toHaveBeenCalled();
});

it("does not ask again after a refusal", async () => {
  const { calls, listener, choice } = begin();
  calls.loadPageSettings.mockResolvedValueOnce({ kind: "refused", message: "no", again: false });
  choice.bringUpToDate();
  await settle();
  choice.bringUpToDate();
  await settle();

  expect(calls.loadPageSettings).toHaveBeenCalledOnce();
  expect(listener.onChoice).not.toHaveBeenCalled();
});

it("a choice of the user wins over the kept one that arrives later", async () => {
  const { listener, choice } = begin();
  choice.bringUpToDate();
  choice.choose(false);
  await settle();

  expect(listener.onChoice.mock.calls).toEqual([[false]]);
});

it("sends one choice at a time, the last one last", async () => {
  const { calls, listener, choice } = begin();
  let answer: (outcome: CallOutcome<undefined>) => void = vi.fn();
  calls.keepPageSettings.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  choice.choose(true);
  choice.choose(false);
  choice.choose(true);
  choice.choose(false);
  await settle();
  expect(sent(calls)).toEqual([true]);

  answer(done);
  await settle();

  expect(sent(calls)).toEqual([true, false]);
  expect(listener.onOutcome.mock.calls).toEqual([[done], [done]]);
});

it("sends a choice again that a silent trainer did not get", async () => {
  const { calls, listener, choice } = begin();
  calls.keepPageSettings.mockResolvedValueOnce(silent);
  choice.choose(true);
  await settle();
  expect(listener.onOutcome.mock.calls).toEqual([[silent]]);

  choice.bringUpToDate();
  await settle();
  choice.bringUpToDate();
  await settle();

  expect(sent(calls)).toEqual([true, true]);
  expect(calls.loadPageSettings).not.toHaveBeenCalled();
});
