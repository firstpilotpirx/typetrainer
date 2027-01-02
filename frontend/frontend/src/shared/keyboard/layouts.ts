import type { ChosenKeyboard } from "./keyboard-choice";

export type Layout = ChosenKeyboard["layout"];

export const LAYOUTS = [
  ["qwerty", "QWERTY"],
  ["colemak", "Colemak"],
  ["colemak_dh", "Colemak-DH"],
  ["dvorak", "Dvorak"],
] as const satisfies readonly (readonly [Layout, string])[];

/** Which sign stands on which key. */
export interface LayoutSigns {
  /** The digits and the three rows below them, ten keys each. */
  readonly rows: readonly string[];
  /** What a standard keyboard has right of these keys, row by row. */
  readonly ends: readonly string[];
  /** What a split keyboard has outside the right hand's keys, row by row. */
  readonly outer: readonly string[];
}

const DIGITS = "1234567890";
const US = { ends: ["-=", "[]", "'", ""], outer: ["=", "-", "'"] };
const QWERTY: LayoutSigns = { ...US, rows: [DIGITS, "qwertyuiop", "asdfghjkl;", "zxcvbnm,./"] };
const SIGNS: ReadonlyMap<Layout, LayoutSigns> = new Map([
  ["colemak", { ...US, rows: [DIGITS, "qwfpgjluy;", "arstdhneio", "zxcvbkm,./"] }],
  ["colemak_dh", { ...US, rows: [DIGITS, "qwfpbjluy;", "arstgmneio", "zxcdvkh,./"] }],
  [
    "dvorak",
    {
      rows: [DIGITS, "',.pyfgcrl", "aoeuidhtns", ";qjkxbmwvz"],
      ends: ["[]", "/=", "-", ""],
      outer: ["=", "/", "-"],
    },
  ],
]);

export function signsOf(layout: Layout): LayoutSigns {
  return SIGNS.get(layout) ?? QWERTY;
}

/** The letters that have a key; every layout has the same ones. */
export const LETTERS: ReadonlySet<string> = new Set(QWERTY.rows.join("").match(/\p{L}/gu));
