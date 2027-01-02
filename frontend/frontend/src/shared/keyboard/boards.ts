import type { KeyboardChoice } from "./keyboard-choice";

export type Board = KeyboardChoice["keyboard"];
export type Layout = KeyboardChoice["layout"];

export const BOARDS = [
  ["standard", "Standard"],
  ["dactyl_3x5", "Dactyl 3×5"],
  ["dactyl_3x6", "Dactyl 3×6"],
  ["dactyl_4x6", "Dactyl 4×6"],
] as const satisfies readonly (readonly [Board, string])[];

export const LAYOUTS = [
  ["qwerty", "QWERTY"],
  ["colemak", "Colemak"],
  ["colemak_dh", "Colemak-DH"],
  ["dvorak", "Dvorak"],
] as const satisfies readonly (readonly [Layout, string])[];

/** The signs of the three rows, ten keys each. */
const QWERTY = ["qwertyuiop", "asdfghjkl;", "zxcvbnm,./"];
const ROWS: ReadonlyMap<Layout, readonly string[]> = new Map([
  ["qwerty", QWERTY],
  ["colemak", ["qwfpgjluy;", "arstdhneio", "zxcvbkm,./"]],
  ["colemak_dh", ["qwfpbjluy;", "arstgmneio", "zxcdvkh,./"]],
  ["dvorak", ["',.pyfgcrl", "aoeuidhtns", ";qjkxbmwvz"]],
]);
/** The signs a standard keyboard has right of these keys, row by row. */
const ENDS = ["[]", "'", ""];
const DVORAK_ENDS = ["/=", "-", ""];
const DIGITS = "1234567890";
/** How many keys of a row the left hand has. */
const HALF = 5;

const isLetter = (sign: string) => /\p{L}/u.test(sign);
/** The letters that have a key; every layout has the same ones. */
export const LETTERS: ReadonlySet<string> = new Set(QWERTY.flatMap((row) => Array.from(row).filter(isLetter)));

function rowsOf(layout: Layout): readonly string[] {
  return ROWS.get(layout) ?? QWERTY;
}

/** The rows of a standard keyboard, each with the signs at its end. */
export function wholeRowsOf(layout: Layout): readonly string[] {
  const ends = layout === "dvorak" ? DVORAK_ENDS : ENDS;
  return rowsOf(layout).map((row, at) => `${row}${ends.at(at) ?? ""}`);
}

/** The rows of both halves of a Dactyl; a space is a key without a sign. */
export function halvesOf(
  board: Exclude<Board, "standard">,
  layout: Layout,
): Readonly<Record<"left" | "right", readonly string[]>> {
  const rows = board === "dactyl_4x6" ? [DIGITS, ...rowsOf(layout)] : rowsOf(layout);
  const outer = board === "dactyl_3x5" ? "" : " ";
  return {
    left: rows.map((row) => outer + row.slice(0, HALF)),
    right: rows.map((row) => row.slice(HALF) + outer),
  };
}
