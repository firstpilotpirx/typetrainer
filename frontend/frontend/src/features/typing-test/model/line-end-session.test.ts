import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { PageSettingsResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { clock, fakeCalls, open, press, settle } from "./fake-trainer";
import { TypingSession } from "./typing-session";

const WORD = "abcdefghi";
/** Two lines of four words. */
const words = Array.from({ length: 8 }, () => WORD);
const line = words.slice(0, 4).join(" ");
const lineKeys = Array.from(line);
const nextLine = line.length + 1;
const withEnter = [
  { start: 0, letters: `${line}↵` },
  { start: nextLine, letters: `${line}↵` },
];
const withSpaces = withEnter.map(({ start }) => ({ start, letters: `${line} ` }));

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

function type(session: TypingSession, ...keys: readonly string[]) {
  return keys.map((key) => session.press(press(key)));
}

const looks = (session: TypingSession, ...places: readonly number[]) =>
  places.map((place) => session.getView().test?.lookOf(place));

async function openWithEnter() {
  const opened = await open(words);
  opened.session.chooseEnterAtLineEnd(true);
  await settle();
  return opened;
}

/** A session whose trainer tells the kept choice when the returned function is called. */
async function openWithLateChoice() {
  const calls = fakeCalls(words);
  let answer: (outcome: CallOutcome<PageSettingsResponse>) => void = vi.fn();
  calls.loadPageSettings.mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  const session = new TypingSession(calls, clock);
  session.open();
  await settle();
  const tell = async () => {
    answer({ kind: "done", value: { enter_at_line_end: true, keyboard: "standard", layout: "qwerty" } });
    await settle();
  };
  return { session, tell };
}

it("Enter moves to the next line", async () => {
  const { calls, session } = await openWithEnter();
  type(session, ...lineKeys);

  expect(type(session, "Enter")).toEqual([true]);

  expect(looks(session, line.length, nextLine)).toEqual(["right", "current"]);
  await vi.advanceTimersByTimeAsync(1000);
  const { lastCall } = calls.recordKeys.mock;
  const enter = { expected: "↵", typed: "↵", word: 3, position: WORD.length, correction: false };
  const keys: unknown = expect.arrayContaining([expect.objectContaining(enter)]);
  expect(lastCall).toEqual(["t1", expect.objectContaining({ keys }), false]);
});

it("Space instead of Enter", async () => {
  const { session } = await openWithEnter();

  type(session, ...lineKeys, " ");

  expect(looks(session, line.length, nextLine)).toEqual(["wrong", "current"]);
});

it("Enter inside a line", async () => {
  const { session } = await openWithEnter();

  type(session, "a", "Enter");

  expect(looks(session, 0, 1, 2)).toEqual(["right", "wrong", "current"]);
  const { test } = session.getView();
  expect([0, 1, 2].map((place) => test?.wrongLetterAt(place))).toEqual([undefined, "↵", undefined]);
});

it("Switch is off", async () => {
  const { session } = await open(words);

  type(session, ...lineKeys, " ");

  expect(session.getView()).toMatchObject({ enterAtLineEnd: false, test: { lines: withSpaces } });
  expect(looks(session, line.length, nextLine)).toEqual(["right", "current"]);
  expect(type(session, "Enter")).toEqual([false]);
  expect(looks(session, nextLine)).toEqual(["current"]);
});

it("Switching before typing", async () => {
  const { calls, session } = await openWithEnter();
  await vi.advanceTimersByTimeAsync(30_000);

  const waiting = { started: false, secondsLeft: 60, cursor: 0 };
  expect(session.getView()).toMatchObject({ enterAtLineEnd: true, test: { ...waiting, lines: withEnter } });
  session.chooseEnterAtLineEnd(false);
  expect(session.getView()).toMatchObject({ enterAtLineEnd: false, test: { ...waiting, lines: withSpaces } });
  expect(calls.startTest).toHaveBeenCalledOnce();
});

it("the choice holds for the next text and for practice", async () => {
  const { session } = await openWithEnter();
  type(session, "Tab");
  await settle();
  expect(session.getView().test?.lines).toEqual(withEnter);

  session.start({ what: "words", group: "all", chosen: [], capitals: false });
  await settle();

  expect(session.getView().test?.lines).toEqual(withEnter);
});

it("Kept after a restart", async () => {
  const { calls, session } = await openWithEnter();
  expect(calls.keepPageSettings).toHaveBeenCalledExactlyOnceWith({ enter_at_line_end: true });

  const { session: next } = await open(words, true);

  expect(next.getView()).toMatchObject({ enterAtLineEnd: true, test: { lines: withEnter } });
  expect(session.getView().trouble).toBeUndefined();
});

it("Choice cannot be kept", async () => {
  const { calls, session } = await open(words);
  calls.keepPageSettings.mockResolvedValueOnce({ kind: "refused", message: "the disk is full", again: true });

  session.chooseEnterAtLineEnd(true);
  await settle();

  expect(session.getView()).toMatchObject({
    enterAtLineEnd: true,
    trouble: "the disk is full",
    test: { lines: withEnter },
  });
});

it("shows the text before the kept choice arrives", async () => {
  const { session, tell } = await openWithLateChoice();
  expect(session.getView()).toMatchObject({ enterAtLineEnd: false, test: { lines: withSpaces } });

  await tell();

  expect(session.getView()).toMatchObject({ enterAtLineEnd: true, test: { lines: withEnter } });
});

it("a choice that arrives after the first letter holds for the next text", async () => {
  const { session, tell } = await openWithLateChoice();
  type(session, "a");

  await tell();

  expect(session.getView().test).toMatchObject({ cursor: 1, lines: withSpaces });
  type(session, "Tab");
  await settle();
  expect(session.getView().test?.lines).toEqual(withEnter);
});

it("the kept choice may come before the text", async () => {
  const calls = fakeCalls(words, true);
  calls.startTest.mockResolvedValueOnce({ kind: "silent" });
  const session = new TypingSession(calls, clock);
  session.open();
  await settle();
  expect(session.getView()).toMatchObject({ enterAtLineEnd: true, test: undefined });

  await vi.advanceTimersByTimeAsync(2000);

  expect(session.getView().test?.lines).toEqual(withEnter);
});

it("asks again for the choice when the trainer was silent", async () => {
  const calls = fakeCalls(words, true);
  calls.loadPageSettings.mockResolvedValueOnce({ kind: "silent" });
  const session = new TypingSession(calls, clock);
  session.open();
  await settle();
  expect(session.getView().enterAtLineEnd).toBe(false);

  await vi.advanceTimersByTimeAsync(2000);

  expect(session.getView().enterAtLineEnd).toBe(true);
});

it("the keyboard is shown at once and kept, and the text stays", async () => {
  const { calls, session } = await openWithEnter();
  type(session, "a");

  session.chooseKeyboard({ keyboard: "dactyl_3x5" });
  session.chooseKeyboard({ layout: "colemak" });
  await settle();

  expect(session.getView()).toMatchObject({ keyboard: "dactyl_3x5", layout: "colemak", enterAtLineEnd: true });
  expect(session.getView().test).toMatchObject({ cursor: 1, lines: withEnter });
  const sent = calls.keepPageSettings.mock.calls.map(([change]) => change);
  expect(sent).toEqual([{ enter_at_line_end: true }, { keyboard: "dactyl_3x5" }, { layout: "colemak" }]);
});
