import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { CallOutcome } from "../../../shared/call-outcome";
import { fakeCalls, settle } from "./fake-trainer";
import { PageChoices } from "./page-choices";

const silent = { kind: "silent" } as const;
const done = { kind: "done", value: undefined } as const;
const ON = { enter_at_line_end: true };
const OFF = { enter_at_line_end: false };
const KEPT = { ...ON, keyboard: "standard", layout: "qwerty" };

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

function begin(kept = true) {
  const calls = fakeCalls([], kept);
  const listener = { onChoice: vi.fn(), onOutcome: vi.fn() };
  return { calls, listener, choices: new PageChoices(calls, listener) };
}

const sent = ({ keepPageSettings }: ReturnType<typeof fakeCalls>) =>
  keepPageSettings.mock.calls.map(([change]) => change);

it("tells the kept choice once and tells nothing about the call", async () => {
  const { calls, listener, choices } = begin();
  choices.bringUpToDate();
  choices.bringUpToDate();
  await settle();
  choices.bringUpToDate();
  await settle();

  expect(calls.loadPageSettings).toHaveBeenCalledOnce();
  expect(listener.onChoice.mock.calls).toEqual([[KEPT]]);
  expect(listener.onOutcome).not.toHaveBeenCalled();
});

it("does not ask again after a refusal", async () => {
  const { calls, listener, choices } = begin();
  calls.loadPageSettings.mockResolvedValueOnce({ kind: "refused", message: "no", again: false });
  choices.bringUpToDate();
  await settle();
  choices.bringUpToDate();
  await settle();

  expect(calls.loadPageSettings).toHaveBeenCalledOnce();
  expect(listener.onChoice).not.toHaveBeenCalled();
});

it("a choice of the user wins over the kept one that arrives later", async () => {
  const { listener, choices } = begin();
  choices.bringUpToDate();
  choices.choose(OFF);
  await settle();

  expect(listener.onChoice.mock.calls).toEqual([[OFF], [{ ...KEPT, ...OFF }]]);
});

it("sends one choice at a time, the last one last", async () => {
  const { calls, listener, choices } = begin();
  let answer: (outcome: CallOutcome<undefined>) => void = vi.fn();
  calls.keepPageSettings.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  choices.choose(ON);
  choices.choose(OFF);
  choices.choose(ON);
  choices.choose(OFF);
  await settle();
  expect(sent(calls)).toEqual([ON]);

  answer(done);
  await settle();

  expect(sent(calls)).toEqual([ON, OFF]);
  expect(listener.onOutcome.mock.calls).toEqual([[done], [done]]);
});

it("sends a choice again that a silent trainer did not get", async () => {
  const { calls, listener, choices } = begin();
  calls.keepPageSettings.mockResolvedValueOnce(silent);
  choices.choose(ON);
  await settle();
  expect(listener.onOutcome.mock.calls).toEqual([[silent]]);

  choices.bringUpToDate();
  await settle();
  choices.bringUpToDate();
  await settle();

  expect(sent(calls)).toEqual([ON, ON]);
  expect(calls.loadPageSettings).toHaveBeenCalledOnce();
});

it("changes a silent trainer did not get wait together, the newer one wins", async () => {
  const { calls, choices } = begin();
  calls.keepPageSettings.mockResolvedValueOnce(silent);
  choices.choose({ keyboard: "dactyl_3x5", layout: "colemak" });
  choices.choose({ layout: "colemak_dh" });
  await settle();

  choices.bringUpToDate();
  await settle();

  expect(sent(calls).at(-1)).toEqual({ keyboard: "dactyl_3x5", layout: "colemak_dh" });
});

it("sends only what the user changed and does not repeat a refused change", async () => {
  const { calls, listener, choices } = begin();
  const refused = { kind: "refused", message: "the disk is full", again: true } as const;
  calls.keepPageSettings.mockResolvedValueOnce(refused);
  choices.choose({ keyboard: "dactyl_4x6" });
  await settle();
  choices.choose(ON);
  await settle();
  choices.bringUpToDate();
  await settle();

  expect(sent(calls)).toEqual([{ keyboard: "dactyl_4x6" }, ON]);
  expect(listener.onOutcome.mock.calls).toEqual([[refused], [done]]);
  expect(listener.onChoice.mock.lastCall).toEqual([{ ...KEPT, keyboard: "dactyl_4x6" }]);
});
