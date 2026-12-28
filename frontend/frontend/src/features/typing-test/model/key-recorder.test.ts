import { expect, it } from "vitest";
import { KeyRecorder } from "./key-recorder";

const places = [
  { letter: "a", word: 0, position: 0 },
  { letter: "t", word: 0, position: 1 },
] as const;
const [first, second] = places;

it("numbers the events and gives a release the place of its press", () => {
  const recorder = new KeyRecorder();

  const events = [
    recorder.press({ code: "KeyA", typed: "x", place: first, atMs: 0, correction: true }),
    recorder.press({ code: "KeyT", typed: "t", place: second, atMs: 90, correction: false }),
    recorder.release({ code: "KeyA", typed: "x", place: second, atMs: 110 }),
  ];

  expect(events).toEqual([
    { seq: 0, kind: "press", at_ms: 0, expected: "a", typed: "x", word: 0, position: 0, correction: true },
    { seq: 1, kind: "press", at_ms: 90, expected: "t", typed: "t", word: 0, position: 1, correction: false },
    { seq: 2, kind: "release", at_ms: 110, expected: "a", typed: "x", word: 0, position: 0, correction: false },
  ]);
});

it("gives a release without a press the current place", () => {
  const release = new KeyRecorder().release({ code: "ShiftLeft", typed: "Shift", place: second, atMs: 5 });

  expect(release).toMatchObject({ seq: 0, kind: "release", expected: "t", typed: "Shift", position: 1 });
});
