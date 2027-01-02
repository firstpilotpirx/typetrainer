import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { open, press, settle, spots, stepLine } from "./fake-trainer";

const withOption = { altKey: true };

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

/** The look of the first letter of a text after one key. */
async function lookAfter(expected: string, key: string, change = {}) {
  const { session } = await open([expected]);
  expect(session.press(press(key, change))).toBe(true);
  return session.getView().test?.lookOf(0);
}

it("Small letter for a capital one", async () => {
  await expect(lookAfter("The", "t")).resolves.toBe("wrong");
  await expect(lookAfter("The", "T")).resolves.toBe("right");
  await expect(lookAfter("the", "T")).resolves.toBe("wrong");
});

it("Symbol typed with Option", async () => {
  await expect(lookAfter("[their]", "[", withOption)).resolves.toBe("right");
});

it("Wrong symbol typed with Option", async () => {
  await expect(lookAfter("[their]", "{", withOption)).resolves.toBe("wrong");
});

it("Dead key", async () => {
  await expect(lookAfter("~12", "Dead", withOption)).resolves.toBe("right");
});

it("a dead key is recorded as the letter of its press, also at its release", async () => {
  const { calls, session } = await open(["~12"]);
  session.press(press("Dead", withOption));
  session.release(press("Dead", withOption));
  await vi.advanceTimersByTimeAsync(1000);

  const keys = ["press", "release"].map((kind): unknown =>
    expect.objectContaining({ kind, expected: "~", typed: "~", position: 0 }),
  );
  expect(calls.recordKeys).toHaveBeenCalledWith("t1", expect.objectContaining({ keys }), false);
});

it("Trainer started again before practice is typed", async () => {
  const { calls, session } = await open();
  session.practise({ of: "all" });
  await settle();
  session.press(press("b"));
  await vi.advanceTimersByTimeAsync(1000);

  const steps = { spots: [...spots], lines: [stepLine(0), stepLine(1), stepLine(2)], layout: "qwerty" };
  const start: unknown = expect.objectContaining({ steps });
  expect(calls.recordKeys).toHaveBeenCalledWith("t2", expect.objectContaining({ start }), false);
});

it("a normal test after practice is no practice", async () => {
  const { calls, session } = await open();
  session.practise({ of: "all" });
  session.start();
  await settle();

  expect(calls.startTest).toHaveBeenLastCalledWith(60);
  expect(session.getView().steps).toBeUndefined();
});

it("takes no key and gets no test while the user chooses", async () => {
  const { calls, session } = await open();
  session.press(press("t"));
  session.rest();
  expect(session.getView()).toMatchObject({ resting: true, test: undefined, results: undefined });

  const taken = ["Tab", "t", "Backspace"].map((key) => session.press(press(key)));
  await vi.advanceTimersByTimeAsync(10_000);

  expect(taken).toEqual([false, false, false]);
  expect(calls.startTest).toHaveBeenCalledOnce();
  expect(calls.recordKeys).toHaveBeenCalledOnce();
  expect(calls.finishTest).not.toHaveBeenCalled();
});

it("drops a test that comes after the user went to the choice", async () => {
  const { session } = await open();
  session.start();
  session.rest();
  await settle();

  expect(session.getView()).toMatchObject({ resting: true, test: undefined });
});
