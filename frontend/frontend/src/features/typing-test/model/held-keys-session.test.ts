import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { open, press, settle } from "./fake-trainer";
import type { TypingSession } from "./typing-session";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

/** The keys marked as pressed, each with whether it is right. */
const heldIn = (session: TypingSession) => Object.fromEntries(session.getView().held);

it("Right key held", async () => {
  const { session } = await open();
  expect(heldIn(session)).toEqual({});

  session.press(press("t"));
  session.press(press("t", { repeat: true }));

  expect(heldIn(session)).toEqual({ t: true });
  expect(session.getView().test).toMatchObject({ cursor: 1, next: "h" });
});

it("Key released", async () => {
  const { session } = await open();
  session.press(press("t"));

  session.release(press("t"));

  expect(heldIn(session)).toEqual({});
});

it("a key is released by its place, whatever letter it gives then", async () => {
  const { session } = await open(["Their"]);
  session.press(press("Shift", { code: "ShiftRight" }));
  session.press(press("T", { code: "KeyT" }));
  session.release(press("Shift", { code: "ShiftRight" }));

  session.release(press("t", { code: "KeyT" }));

  expect(heldIn(session)).toEqual({});
});

it("Wrong key", async () => {
  const { session } = await open();

  session.press(press("r"));

  expect(heldIn(session)).toEqual({ r: false });
  session.press(press("h"));
  expect(heldIn(session)).toEqual({ r: false, h: true });
});

it("Another layout on the computer", async () => {
  const { session } = await open(["so"]);
  session.chooseKeyboard({ layout: "colemak" });

  session.press(press("s", { code: "KeyS" }));

  expect(heldIn(session)).toEqual({ s: true });
});

it("Two keys at once", async () => {
  const { session } = await open();
  session.press(press("t"));
  session.press(press("h"));
  expect(heldIn(session)).toEqual({ t: true, h: true });

  session.release(press("t"));

  expect(heldIn(session)).toEqual({ h: true });
});

it("Page left with a key held", async () => {
  const { session } = await open();
  session.press(press("t"));

  session.letGo();

  expect(heldIn(session)).toEqual({});
  session.press(press("h"));
  session.hide();
  expect(heldIn(session)).toEqual({});
});

it("a new test and a rest forget the held keys", async () => {
  const { session } = await open();
  session.press(press("t"));
  session.press(press("Tab"));
  await settle();
  expect(heldIn(session)).toEqual({});

  session.press(press("t"));
  session.rest();

  expect(heldIn(session)).toEqual({});
});

it("Shift and Backspace are never wrong, a key without a letter is not shown", async () => {
  const { session } = await open();
  session.press(press("Shift", { code: "ShiftLeft" }));
  expect(heldIn(session)).toEqual({ ShiftLeft: true });

  session.press(press("Backspace"));
  session.press(press("F5"));
  session.press(press("Control"));
  session.press(press("c", { metaKey: true }));

  expect(heldIn(session)).toEqual({ ShiftLeft: true, Backspace: true });
});

it("nothing is next after the whole text", async () => {
  const { session } = await open(["a"]);
  expect(session.getView().test?.next).toBe("a");
  session.press(press("a"));
  expect(session.getView().test?.next).toBe(" ");

  session.press(press(" "));

  expect(session.getView().test?.next).toBeUndefined();
});

it("the journal gets the keys as before, also when the page is left", async () => {
  const { calls, session } = await open();
  session.press(press("t"));
  session.letGo();
  session.release(press("t"));
  session.press(press("r"));
  await vi.advanceTimersByTimeAsync(1000);

  const right = { expected: "t", typed: "t", word: 0, position: 0, at_ms: 0, correction: false };
  const wrong = { ...right, expected: "h", typed: "r", position: 1 };
  const keys = [
    { ...right, seq: 0, kind: "press" },
    { ...right, seq: 1, kind: "release" },
    { ...wrong, seq: 2, kind: "press" },
  ];
  expect(calls.recordKeys).toHaveBeenCalledExactlyOnceWith("t1", expect.objectContaining({ keys }), false);
});
