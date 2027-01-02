import type { ChosenKeyboard } from "./keyboard-choice";

export type Board = ChosenKeyboard["keyboard"];

/** Every keyboard of the list, in its groups. */
export const BOARD_GROUPS = [
  ["Standard", [["standard", "Standard"]]],
  [
    "Dactyl",
    [
      ["dactyl_3x5", "Dactyl 3×5"],
      ["dactyl_3x6", "Dactyl 3×6"],
      ["dactyl_4x6", "Dactyl 4×6"],
    ],
  ],
  [
    "Split",
    [
      ["totem", "Totem"],
      ["corne_3x5", "Corne 3×5"],
      ["corne_3x6", "Corne 3×6"],
      ["ferris_sweep", "Ferris Sweep"],
      ["lily58", "Lily58"],
      ["sofle", "Sofle"],
      ["kyria", "Kyria"],
      ["ergodox", "ErgoDox"],
      ["moonlander", "Moonlander"],
    ],
  ],
  ["Ortholinear", [["planck", "Planck"]]],
] as const satisfies readonly (readonly [string, readonly (readonly [Board, string])[]])[];

/** A key beside the columns of a half; a whole one unless it has another size. */
interface SideKey {
  readonly x: number;
  readonly y: number;
  readonly w?: number;
  readonly h?: number;
  /** In degrees. */
  readonly turn?: number;
  /** The sign on the left half and the one on the right half. */
  readonly signs?: string;
}

/** The left half of a split keyboard in pixels; the right one mirrors it. */
export interface HalfShape {
  /** How far each column stands down, from the outer to the inner one; the outer one of six has no letters. */
  readonly down: string;
  /** The middle between the halves. */
  readonly axis: number;
  readonly hasDigits?: true;
  /** Left edge of the first column. */
  readonly from?: number;
  /** How many keys wide the outer column is. */
  readonly outer?: number;
  /** Left edge of a row of five keys below the letters. */
  readonly below?: number;
  readonly more: readonly SideKey[];
}

const SHIFT = "⇧⇧";
/** Space for the left thumb, Enter for the right one. */
const THUMB = "␣↵";
const BRACKETS = "[]";

export const HALVES: ReadonlyMap<Board, HalfShape> = new Map<Board, HalfShape>([
  [
    "dactyl_3x5",
    {
      down: "30 2 0 3 2",
      axis: 404,
      more: [
        { x: 203, y: 187, turn: 15, signs: SHIFT },
        { x: 265, y: 213, turn: 27 },
        { x: 315, y: 253, turn: 38, signs: THUMB },
      ],
    },
  ],
  [
    "dactyl_3x6",
    {
      down: "34 30 2 0 3 2",
      axis: 462,
      more: [
        { x: 261, y: 187, turn: 15 },
        { x: 323, y: 213, turn: 27 },
        { x: 373, y: 253, turn: 38, signs: THUMB },
      ],
    },
  ],
  [
    "dactyl_4x6",
    {
      hasDigits: true,
      down: "34 30 2 0 3 2",
      axis: 462,
      more: [
        { x: 261, y: 245, turn: 15 },
        { x: 323, y: 271, turn: 27 },
        { x: 373, y: 311, turn: 38, signs: THUMB },
      ],
    },
  ],
  [
    "totem",
    {
      down: "52 16 0 16 24",
      from: 58,
      axis: 428,
      more: [
        { x: 0, y: 146 },
        { x: 206, y: 198, signs: SHIFT },
        { x: 267, y: 204, turn: 12 },
        { x: 325, y: 223, turn: 24, signs: THUMB },
      ],
    },
  ],
  [
    "corne_3x5",
    {
      down: "22 7 0 7 14",
      axis: 372,
      more: [
        { x: 150, y: 188, signs: SHIFT },
        { x: 211, y: 194, turn: 12 },
        { x: 271, y: 196, h: 81, turn: 24, signs: THUMB },
      ],
    },
  ],
  [
    "corne_3x6",
    {
      down: "22 22 7 0 7 14",
      axis: 430,
      more: [
        { x: 208, y: 188 },
        { x: 269, y: 194, turn: 12 },
        { x: 329, y: 196, h: 81, turn: 24, signs: THUMB },
      ],
    },
  ],
  [
    "ferris_sweep",
    {
      down: "54 18 0 16 24",
      axis: 356,
      more: [
        { x: 207, y: 206, turn: 8, signs: SHIFT },
        { x: 266, y: 222, turn: 22, signs: THUMB },
      ],
    },
  ],
  [
    "lily58",
    {
      hasDigits: true,
      down: "22 22 7 0 7 14",
      axis: 440,
      more: [
        { x: 350, y: 160, signs: BRACKETS },
        { x: 150, y: 240 },
        { x: 208, y: 240 },
        { x: 266, y: 246 },
        { x: 329, y: 248, h: 81, turn: 24, signs: THUMB },
      ],
    },
  ],
  [
    "sofle",
    {
      hasDigits: true,
      down: "22 22 7 0 7 14",
      axis: 430,
      more: [
        { x: 92, y: 256 },
        { x: 150, y: 244 },
        { x: 208, y: 240 },
        { x: 269, y: 246, turn: 10 },
        { x: 329, y: 244, h: 81, turn: 24, signs: THUMB },
      ],
    },
  ],
  [
    "kyria",
    {
      down: "44 44 14 0 14 22",
      axis: 470,
      more: [
        { x: 352, y: 128, turn: 20 },
        { x: 408, y: 152, turn: 28 },
        { x: 122, y: 188 },
        { x: 181, y: 188 },
        { x: 241, y: 196, turn: 10 },
        { x: 300, y: 211, turn: 20, signs: THUMB },
        { x: 355, y: 236, turn: 28 },
      ],
    },
  ],
  [
    "ergodox",
    {
      hasDigits: true,
      outer: 1.5,
      down: "22 22 8 0 8 14",
      axis: 562,
      below: 29,
      more: [
        { x: 377, y: 14 },
        { x: 377, y: 72, h: 81, signs: BRACKETS },
        { x: 377, y: 159, h: 81 },
        { x: 440, y: 262 },
        { x: 498, y: 262 },
        { x: 382, y: 320, h: 110, signs: THUMB },
        { x: 440, y: 320, h: 110 },
        { x: 498, y: 320 },
        { x: 498, y: 378 },
      ],
    },
  ],
  [
    "moonlander",
    {
      hasDigits: true,
      down: "22 22 8 0 8 14",
      axis: 540,
      below: 0,
      more: [
        { x: 348, y: 14 },
        { x: 348, y: 72, signs: BRACKETS },
        { x: 348, y: 130 },
        { x: 340, y: 262, h: 81, turn: 24, signs: THUMB },
        { x: 395, y: 287, h: 81, turn: 24 },
        { x: 450, y: 312, h: 81, turn: 24 },
        { x: 404, y: 226, w: 104.2, turn: 24 },
      ],
    },
  ],
]);
