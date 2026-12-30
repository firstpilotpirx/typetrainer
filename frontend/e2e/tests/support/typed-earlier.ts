import type { JournalLine } from "./trainer";

const WORD = "their";
const WORDS = 12;
const DAY_MS = 86_400_000;
const KEY_MS = 200;

/**
 * The journal of a test typed at noon that many days ago: twelve times "their" at 60 words a minute, with a wrong "h"
 * in the first words.
 */
export function typedEarlier(daysAgo: number, wrongWords: number): JournalLine[] {
  const id = String(daysAgo).padStart(32, "0");
  const noon = `${new Date(Date.now() - daysAgo * DAY_MS).toISOString().slice(0, 10)}T12:00:00+00:00`;
  const common = { v: 1, test: id };
  const keys = Array.from({ length: WORDS }, (_, word) =>
    Array.from(`${WORD} `, (expected, position) => ({
      ...common,
      type: "key",
      seq: word * (WORD.length + 1) + position,
      kind: "press",
      at_ms: (word * (WORD.length + 1) + position) * KEY_MS,
      expected,
      typed: expected === "h" && word < wrongWords ? "x" : expected,
      word,
      position,
      correction: false,
    })),
  ).flat();
  const words = Array.from({ length: WORDS }, () => WORD);
  return [
    { ...common, type: "test_started", mode: "normal", seconds: 60, started_at: noon, words },
    ...keys,
    { ...common, type: "test_finished", ended: "stopped", elapsed_ms: keys.length * KEY_MS },
  ];
}
