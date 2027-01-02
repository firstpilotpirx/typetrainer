import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { CallOutcome } from "../../../shared/call-outcome";
import { clock, fakeCalls, NO_CHOICES, open, settle, stepLine, type } from "./fake-trainer";
import type { KeptChoices } from "./trainer-calls";
import { TypingSession } from "./typing-session";
import { USUAL_START } from "./typing-start";

const homeRow = { what: "letters", mix: "home-row", capitals: false } as const;
const ofWords = { what: "words", items: ["their"], capitals: false } as const;
const inQwerty = { ...homeRow, layout: "qwerty" };
const inColemak = { ...homeRow, layout: "colemak" };
const COLEMAK = { layout: "colemak" } as const;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

async function learn(wish: typeof homeRow | typeof ofWords = homeRow) {
  const opened = await open();
  opened.session.learn(wish);
  await settle();
  return opened;
}

const sent = ({ keepPageSettings }: ReturnType<typeof fakeCalls>) =>
  keepPageSettings.mock.calls.map(([change]) => change);

it("One choice for lessons and Repeat", async () => {
  const { calls, session } = await learn();
  session.showKeyboard(true);

  expect(session.getView()).toMatchObject({ keyboardInLessons: true, keyboardInTests: false });
  session.practise({ of: "all" });
  await settle();
  session.showKeyboard(false);
  await settle();

  expect(session.getView()).toMatchObject({ keyboardInLessons: false, keyboardInTests: false });
  expect(sent(calls)).toEqual([{ keyboard_in_lessons: true }, { keyboard_in_lessons: false }]);
});

it("Tests have their own choice", async () => {
  const { calls, session } = await open();

  session.showKeyboard(true);
  await settle();

  expect(session.getView()).toMatchObject({ keyboardInLessons: false, keyboardInTests: true });
  expect(sent(calls)).toEqual([{ keyboard_in_tests: true }]);
});

it("Layout picked in a mix of letters", async () => {
  const { calls, session } = await learn();
  await vi.advanceTimersByTimeAsync(3000);

  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startLesson.mock.calls).toEqual([[inQwerty], [inColemak]]);
  expect(session.getView()).toMatchObject({ layout: "colemak", lesson: homeRow, test: { started: false } });
  type(session, "b");
  await vi.advanceTimersByTimeAsync(1000);
  const steps: unknown = expect.objectContaining({ layout: "colemak" });
  const start: unknown = expect.objectContaining({ steps });
  expect(calls.recordKeys).toHaveBeenLastCalledWith("t3", expect.objectContaining({ start }), false);
});

it("Repeat with letters begins anew in the picked layout", async () => {
  const { calls, session } = await open();
  session.practise({ of: "all" });
  await settle();

  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startSteps.mock.calls).toEqual([
    [300, { of: "all", layout: "qwerty" }],
    [300, { of: "all", layout: "colemak" }],
  ]);
});

it("a layout picked while the lesson is on its way goes with it", async () => {
  const { calls, session } = await open();
  session.learn(homeRow);
  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startLesson.mock.calls).toEqual([[inQwerty], [inColemak]]);
  type(session, "b");
  await vi.advanceTimersByTimeAsync(1000);
  expect(calls.recordKeys).toHaveBeenLastCalledWith("t3", expect.anything(), false);
});

it("the kept layout that arrives late begins the waiting lesson anew", async () => {
  const calls = fakeCalls();
  const { promise, resolve } = Promise.withResolvers<CallOutcome<KeptChoices>>();
  calls.loadPageSettings.mockReturnValueOnce(promise);
  const session = new TypingSession(calls, clock, { ...USUAL_START, lesson: homeRow });
  session.open();
  await settle();

  resolve({ kind: "done", value: { ...NO_CHOICES, ...COLEMAK, keyboard: "totem", keyboard_in_lessons: true } });
  await settle();

  expect(calls.startLesson.mock.calls).toEqual([[inQwerty], [inColemak]]);
  expect(session.getView()).toMatchObject({ keyboard: "totem", keyboardInLessons: true });
});

it("a text without letters stays when the layout changes", async () => {
  const calls = fakeCalls();
  const words = { what: "words", name: "their" } as const;
  calls.startLesson.mockResolvedValueOnce({
    kind: "done",
    value: {
      id: "w1",
      seconds: 3600,
      spots: [words],
      lines: [{ ...stepLine(0), ...words }],
      lesson: { capitals: false },
    },
  });
  const session = new TypingSession(calls, clock, { ...USUAL_START, lesson: ofWords });
  session.open();
  await settle();

  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startLesson).toHaveBeenCalledOnce();
});

it("a typed lesson and the same layout begin nothing anew", async () => {
  const { calls, session } = await learn();
  session.chooseKeyboard({ layout: "qwerty", keyboard: "totem" });
  type(session, "b");

  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startLesson).toHaveBeenCalledOnce();
  expect(session.getView().test?.cursor).toBe(1);
});

it("Layout picked in a test", async () => {
  const { calls, session } = await open();
  const before = session.getView().test?.lines;

  session.chooseKeyboard(COLEMAK);
  await settle();

  expect(calls.startTest).toHaveBeenCalledOnce();
  expect(session.getView()).toMatchObject({ layout: "colemak", test: { lines: before } });
});
