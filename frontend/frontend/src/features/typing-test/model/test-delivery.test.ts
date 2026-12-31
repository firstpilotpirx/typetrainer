import { expect, it, vi } from "vitest";
import type { KeyEventRequest, ResultsResponse } from "../../../shared/api";
import type { CallOutcome } from "../../../shared/call-outcome";
import { TestDelivery } from "./test-delivery";

const start = { seconds: 60, words: ["a"], started_at: "2026-01-31T09:30:00+01:00" };
const results: ResultsResponse = { speed: 40, accuracy: 90, consistency: 80, speed_by_time: [] };
const silent = { kind: "silent" } as const;
const recorded: CallOutcome<undefined> = { kind: "done", value: undefined };

const key = (seq: number): KeyEventRequest => ({
  seq,
  kind: "press",
  at_ms: seq,
  expected: "a",
  typed: "a",
  word: 0,
  position: 0,
  correction: false,
});

/** The keys of these numbers with the start of the test. */
const firstKeys = (...numbers: number[]) => ({ start, keys: numbers.map(key) });

function deliver() {
  const recordKeys = vi.fn((): Promise<CallOutcome<undefined>> => Promise.resolve(recorded));
  const finishTest = vi.fn((): Promise<CallOutcome<ResultsResponse>> =>
    Promise.resolve({ kind: "done", value: results }),
  );
  const onOutcome = vi.fn();
  const onResults = vi.fn();
  const delivery = new TestDelivery(
    "t1",
    { recordKeys, finishTest, addLine: vi.fn() },
    { onOutcome, onResults, onLine: vi.fn() },
  );
  delivery.begin(start);
  return { delivery, recordKeys, finishTest, onOutcome, onResults };
}

/** A delivery whose first key got that answer. */
async function deliverOnce(answer: CallOutcome<undefined>) {
  const made = deliver();
  made.recordKeys.mockResolvedValueOnce(answer);
  made.delivery.add(key(0));
  await made.delivery.deliver();
  return made;
}

it("sends the start until the first keys are accepted", async () => {
  const { delivery, recordKeys } = await deliverOnce(silent);
  delivery.add(key(1));
  await delivery.deliver();
  delivery.add(key(2));
  await delivery.deliver();

  expect(recordKeys.mock.calls).toEqual([
    ["t1", firstKeys(0), false],
    ["t1", firstKeys(0, 1), false],
    ["t1", { keys: [key(2)] }, false],
  ]);
});

it("sends nothing without a key", async () => {
  const { delivery, recordKeys } = deliver();
  await delivery.deliver();

  expect(recordKeys).not.toHaveBeenCalled();
});

it("sends one request at a time and the keys that came meanwhile before the end", async () => {
  const { delivery, recordKeys, finishTest, onResults } = deliver();
  delivery.add(key(0));
  const sending = delivery.deliver();
  delivery.add(key(1));
  await delivery.end({ ended: "stopped", elapsed_ms: 5 });
  await sending;

  expect(recordKeys.mock.calls).toEqual([
    ["t1", { start, keys: [key(0)] }, false],
    ["t1", { keys: [key(1)] }, false],
  ]);
  expect(finishTest).toHaveBeenCalledExactlyOnceWith("t1", { ended: "stopped", elapsed_ms: 5 });
  expect(onResults).toHaveBeenCalledExactlyOnceWith(results);
  expect(delivery.settled).toBe(true);
});

it("asks for the end again when nobody answered", async () => {
  const { delivery, finishTest, onResults, onOutcome } = deliver();
  finishTest.mockResolvedValueOnce(silent);
  delivery.add(key(0));
  await delivery.end({ ended: "time", elapsed_ms: 60_000 });
  expect(onResults).not.toHaveBeenCalled();
  expect(onOutcome).toHaveBeenLastCalledWith(silent);

  await delivery.deliver();

  expect(onResults).toHaveBeenCalledOnce();
});

it("gives up after a refusal that will not change", async () => {
  const { delivery, recordKeys, onOutcome } = deliver();
  const refused = { kind: "refused", message: "the keys are wrong", again: false } as const;
  recordKeys.mockResolvedValue(refused);
  delivery.add(key(0));
  await delivery.deliver();
  delivery.add(key(1));
  await delivery.deliver();

  expect(recordKeys).toHaveBeenCalledOnce();
  expect(onOutcome).toHaveBeenCalledExactlyOnceWith(refused);
  expect(delivery.settled).toBe(true);
});

it("keeps the keys after a refusal that may change", async () => {
  const { delivery, recordKeys } = await deliverOnce({ kind: "refused", message: "the disk is full", again: true });
  await delivery.deliver();

  expect(recordKeys).toHaveBeenCalledTimes(2);
  expect(recordKeys).toHaveBeenLastCalledWith("t1", { start, keys: [key(0)] }, false);
});

it("has nothing to send when the page closes after everything was accepted", async () => {
  const { delivery, recordKeys } = await deliverOnce(recorded);
  await delivery.sendBeforeClosing();

  expect(recordKeys).toHaveBeenCalledOnce();
});

it("keeps the keys and says nothing when nobody answers the closing page", async () => {
  const { delivery, recordKeys, onOutcome } = deliver();
  recordKeys.mockResolvedValueOnce(silent);
  delivery.add(key(0));
  await delivery.sendBeforeClosing();
  expect(onOutcome).not.toHaveBeenCalled();

  await delivery.deliver();

  expect(recordKeys).toHaveBeenLastCalledWith("t1", { start, keys: [key(0)] }, false);
});

it("sends everything unconfirmed when the page closes, beside a request on its way", async () => {
  const { delivery, recordKeys } = deliver();
  delivery.add(key(0));
  const sending = delivery.deliver();
  delivery.add(key(1));
  await delivery.sendBeforeClosing();
  await sending;
  await delivery.deliver();

  expect(recordKeys.mock.calls).toEqual([
    ["t1", firstKeys(0), false],
    ["t1", firstKeys(0, 1), true],
  ]);
});

it("a left test is settled once its keys are accepted", async () => {
  const { delivery, finishTest } = deliver();
  delivery.add(key(0));
  const leaving = delivery.leave();
  expect(delivery.settled).toBe(false);
  await leaving;

  expect(delivery.settled).toBe(true);
  expect(finishTest).not.toHaveBeenCalled();
});
