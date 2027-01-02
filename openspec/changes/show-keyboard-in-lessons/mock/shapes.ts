/** Every keyboard as a list of keys, in pixels; a whole key is 52 wide and the next one stands 58 further. */
export interface Key {
  readonly x: number;
  readonly y: number;
  readonly w?: number;
  readonly h?: number;
  readonly turn?: number;
  /** The sign on the key; empty for a key without one. */
  readonly sign: string;
}
const P = 58;
const K = 52;
const wide = (units: number) => units * P - 6;

const LAYOUTS = {
  qwerty: { rows: ["1234567890", "qwertyuiop", "asdfghjkl;", "zxcvbnm,./"], ends: ["-=", "[]", "'"], outer: ["=", "-", "'"] },
  colemak: { rows: ["1234567890", "qwfpgjluy;", "arstdhneio", "zxcvbkm,./"], ends: ["-=", "[]", "'"], outer: ["=", "-", "'"] },
  colemak_dh: { rows: ["1234567890", "qwfpbjluy;", "arstgmneio", "zxcdvkh,./"], ends: ["-=", "[]", "'"], outer: ["=", "-", "'"] },
  dvorak: { rows: ["1234567890", "',.pyfgcrl", "aoeuidhtns", ";qjkxbmwvz"], ends: ["[]", "/=", "-"], outer: ["=", "/", "-"] },
} as const;
export type Layout = keyof typeof LAYOUTS;

/** The left half of a split keyboard; the right one mirrors it. */
interface Half {
  readonly digits?: boolean;
  /** How far each column stands down, from the outer to the inner one; six with an outer column. */
  readonly down: readonly number[];
  /** Left edge of the first column. */
  readonly from?: number;
  readonly outerWidth?: number;
  /** The middle between the halves. */
  readonly axis: number;
  /** x, y, turn, width, height, sign on the left, sign on the right. */
  readonly more: readonly (readonly [number, number, number, number, number, string, string])[];
  readonly top?: string;
}
const one = (x: number, y: number, turn = 0, left = "", right = left) => [x, y, turn, K, K, left, right] as const;
const tall = (x: number, y: number, turn: number, units: number, left = "", right = left) => [x, y, turn, K, wide(units), left, right] as const;

const LOW = [0, 1, 2, 3, 4].map((at) => one(at * P + (at === 0 ? 29 : 29), 4 * P + [22, 22, 8, 0, 8][at]!));
const HALVES: Record<string, Half> = {
  dactyl_3x5: { down: [30, 2, 0, 3, 2], axis: 404, more: [one(203, 187, 15, "⇧"), one(265, 213, 27), one(315, 253, 38, "␣", "↵")] },
  dactyl_3x6: { down: [34, 30, 2, 0, 3, 2], axis: 462, more: [one(261, 187, 15), one(323, 213, 27), one(373, 253, 38, "␣", "↵")] },
  dactyl_4x6: { digits: true, down: [34, 30, 2, 0, 3, 2], axis: 462, more: [one(261, 245, 15), one(323, 271, 27), one(373, 311, 38, "␣", "↵")] },
  totem: { down: [52, 16, 0, 16, 24], from: P, axis: 428, more: [one(0, 2 * P + 30), one(206, 198, 0, "⇧"), one(267, 204, 12), one(325, 223, 24, "␣", "↵")] },
  corne_3x5: { down: [22, 7, 0, 7, 14], axis: 372, more: [one(150, 188, 0, "⇧"), one(211, 194, 12), tall(271, 196, 24, 1.5, "␣", "↵")] },
  corne_3x6: { down: [22, 22, 7, 0, 7, 14], axis: 430, more: [one(208, 188), one(269, 194, 12), tall(329, 196, 24, 1.5, "␣", "↵")] },
  ferris_sweep: { down: [54, 18, 0, 16, 24], axis: 356, more: [one(207, 206, 8, "⇧"), one(266, 222, 22, "␣", "↵")] },
  lily58: { digits: true, down: [22, 22, 7, 0, 7, 14], axis: 440, more: [one(350, 2 * P + 44, 0, "[", "]"), one(150, 240), one(208, 240), one(266, 246), tall(329, 248, 24, 1.5, "␣", "↵")] },
  sofle: { digits: true, down: [22, 22, 7, 0, 7, 14], axis: 430, more: [one(92, 256), one(150, 244), one(208, 240), one(269, 246, 10), tall(329, 244, 24, 1.5, "␣", "↵")] },
  kyria: { down: [44, 44, 14, 0, 14, 22], axis: 470, more: [one(352, 128, 20), one(408, 152, 28), one(122, 188), one(181, 188), one(241, 196, 10), one(300, 211, 20, "␣", "↵"), one(355, 236, 28)] },
  ergodox: {
    digits: true, outerWidth: 1.5, down: [22, 22, 8, 0, 8, 14], axis: 562, top: "ergodox",
    more: [one(377, 14), tall(377, P + 14, 0, 1.5, "[", "]"), tall(377, P * 2.5 + 14, 0, 1.5), ...LOW,
      one(440, 262), one(498, 262), tall(382, 320, 0, 2, "␣", "↵"), tall(440, 320, 0, 2), one(498, 320), one(498, 378)],
  },
  moonlander: {
    digits: true, down: [22, 22, 8, 0, 8, 14], axis: 540, top: "ergodox",
    more: [one(348, 14), one(348, P + 14, 0, "[", "]"), one(348, 2 * P + 14), ...[0, 1, 2, 3, 4].map((at) => one(at * P, 4 * P + [22, 22, 8, 0, 8][at]!)),
      tall(340, 262, 24, 1.5, "␣", "↵"), tall(395, 287, 24, 1.5), tall(450, 312, 24, 1.5), [404, 226, 24, wide(1.9), K, "", ""]],
  },
};

function split(half: Half, layout: Layout): readonly Key[] {
  const { rows, outer } = LAYOUTS[layout];
  const { digits = false, down, from = 0, outerWidth = 1, axis, more } = half;
  const hasOuter = down.length === 6;
  const big = half.top === "ergodox";
  const lefts = hasOuter ? [big ? "=" : "`", "", "", "⇧"] : [];
  const rights = hasOuter ? (big ? ["-", "\\", outer[2], "⇧"] : [outer[0], digits ? outer[1] : "⌫", outer[2], "⇧"]) : [];
  const first = digits ? 0 : 1;
  const keys: Key[] = [];
  const both = (x: number, y: number, turn: number, w: number, h: number, left: string, right: string) => {
    keys.push({ x, y, w, h, turn, sign: left }, { x: 2 * axis - x - w, y, w, h, turn: -turn, sign: right });
  };
  for (let row = first; row < 4; row += 1) {
    const signs = rows[row]!;
    down.forEach((lower, column) => {
      const at = hasOuter ? column - 1 : column;
      const isOuter = at < 0;
      const shift = (outerWidth - 1) * P;
      both(from + column * P + (isOuter ? 0 : shift), (row - first) * P + lower, 0, isOuter ? wide(outerWidth) : K, K,
        isOuter ? lefts[row]! : signs[at]!, isOuter ? rights[row]! : signs[9 - at]!);
    });
  }
  more.forEach((key) => { both(...key); });
  return keys;
}

function standard(layout: Layout): readonly Key[] {
  const { rows, ends } = LAYOUTS[layout];
  const line = (row: number, before: readonly [string, number] , signs: string, after: readonly [string, number] | undefined): Key[] => {
    const keys: Key[] = [];
    let x = 0;
    const put = (sign: string, units: number) => { keys.push({ x, y: row * P, w: wide(units), sign }); x += units * P; };
    put(...before);
    for (const sign of signs) put(sign, 1);
    if (after) put(...after);
    return keys;
  };
  return [
    ...line(0, ["`", 1], rows[0] + ends[0], ["⌫", 2]),
    ...line(1, ["", 1.5], rows[1] + ends[1], ["\\", 1.5]),
    ...line(2, ["", 1.75], rows[2] + ends[2], ["↵", 2.25]),
    ...line(3, ["⇧", 2.25], rows[3], ["⇧", 2.75]),
    { x: 3.75 * P, y: 4 * P, w: wide(6.25), sign: "␣" },
  ];
}

function planck(layout: Layout): readonly Key[] {
  const { rows, outer } = LAYOUTS[layout];
  const lines = [["", ...rows[1], "⌫"], ["", ...rows[2], outer[2]], ["⇧", ...rows[3], "↵"]];
  const keys: Key[] = lines.flatMap((line, row) => line.map((sign, at) => ({ x: at * P, y: row * P, sign })));
  const last = [0, 1, 2, 3, 4, 7, 8, 9, 10, 11].map((at) => ({ x: at * P, y: 3 * P, sign: "" }));
  return [...keys, ...last, { x: 5 * P, y: 3 * P, w: wide(2), sign: "␣" }];
}

export function keysOf(board: string, layout: Layout): readonly Key[] {
  if (board === "standard") return standard(layout);
  if (board === "planck") return planck(layout);
  return split(HALVES[board]!, layout);
}

export const GROUPS = [
  ["Standard", [["standard", "Standard"]]],
  ["Dactyl", [["dactyl_3x5", "Dactyl 3×5"], ["dactyl_3x6", "Dactyl 3×6"], ["dactyl_4x6", "Dactyl 4×6"]]],
  ["Split", [["totem", "Totem"], ["corne_3x5", "Corne 3×5"], ["corne_3x6", "Corne 3×6"], ["ferris_sweep", "Ferris Sweep"], ["lily58", "Lily58"], ["sofle", "Sofle"], ["kyria", "Kyria"], ["ergodox", "ErgoDox"], ["moonlander", "Moonlander"]]],
  ["Ortholinear", [["planck", "Planck"]]],
] as const;

/** The key that gives a sign with Shift. */
const SHIFTED = new Map(Array.from("~!@#$%^&*()_+{}|:\"<>?", (sign, at) => [sign, Array.from("`1234567890-=[]\\;',./")[at]!]));
export function keyOf(sign: string): { readonly key: string; readonly shift: boolean } {
  if (sign === " ") return { key: "␣", shift: false };
  const base = SHIFTED.get(sign);
  if (base !== undefined) return { key: base, shift: true };
  return { key: sign.toLowerCase(), shift: sign !== sign.toLowerCase() };
}
