import type { BoardPart, Key } from "./board-parts";

/** What a marked key tells: press it next, or it is held down and right or wrong. */
export type Mark = "next" | "right" | "wrong";

/** The signs of Shift and the keys that give them, as on a US keyboard in every layout. */
const WITH_SHIFT = '~!@#$%^&*()_+{}|:"<>?';
const WITHOUT = "`1234567890-=[]\\;',./";
const NAMED: ReadonlyMap<string, string> = new Map([
  [" ", "␣"],
  ["Backspace", "⌫"],
]);

/** The sign on the key that gives this letter, and whether Shift is needed. */
function keyFor(letter: string): { readonly sign: string; readonly hasShift: boolean } {
  const at = WITH_SHIFT.indexOf(letter);
  if (at >= 0) return { sign: WITHOUT.charAt(at), hasShift: true };
  const small = letter.toLowerCase();
  return { sign: NAMED.get(letter) ?? small, hasShift: small !== letter };
}

interface Marks {
  readonly marks: ReadonlyMap<Key, Mark>;
  /** The keyboard has no key for the next letter. */
  readonly isMissing: boolean;
}

/** Which keys are marked; a held one covers the mark of the next one. */
export function marksOf(
  parts: readonly BoardPart[],
  next: string | undefined,
  held: ReadonlyMap<string, boolean>,
): Marks {
  const keys = parts.flatMap((part) => part.keys);
  const find = (letter: string) => {
    const { sign } = keyFor(letter);
    return keys.find((key) => key.sign === sign);
  };
  const shiftOf = (isRight: boolean) => {
    const shifts = keys.filter(({ sign }) => sign === "⇧");
    return shifts.find((shift) => shift.isRight === isRight) ?? shifts[0];
  };
  const heldKey = (name: string) => (name.startsWith("Shift") ? shiftOf(name === "ShiftRight") : find(name));
  const marks = new Map<Key, Mark>();
  const mark = (key: Key | undefined, as: Mark) => {
    if (key !== undefined) marks.set(key, as);
  };

  const target = next === undefined ? undefined : find(next);
  mark(target, "next");
  // Shift is for the other hand.
  if (next !== undefined && target !== undefined && keyFor(next).hasShift) mark(shiftOf(!target.isRight), "next");
  for (const [name, isRight] of held) mark(heldKey(name), isRight ? "right" : "wrong");
  return { marks, isMissing: next !== undefined && target === undefined };
}
