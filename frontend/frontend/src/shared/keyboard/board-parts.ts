import type { ChosenKeyboard } from "./keyboard-choice";
import { type LayoutSigns, signsOf } from "./layouts";
import { HALVES, type HalfShape } from "./shapes";

/** One key of the picture, in pixels from the corner of its part. */
export interface Key {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly turn: number;
  /** A space for none. */
  readonly sign: string;
  /** The right hand presses it. */
  readonly isRight: boolean;
}

/** The keys that stand together: a half of a split keyboard or all rows of a whole one. */
export interface BoardPart {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  readonly keys: readonly Key[];
}

/** From one key to the next one, and the gap in it. */
const PITCH = 58;
const GAP = 6;
const KEY = PITCH - GAP;
/** The corners of a turned key stand this much lower. */
const CORNER = 12;
/** How many keys of a row one hand has. */
const HAND = 5;

const wide = (units: number) => units * PITCH - GAP;

function partOf(name: string, width: number, keys: readonly Key[]): BoardPart {
  const height = Math.max(...keys.map(({ y, h, turn }) => y + h + (turn === 0 ? 0 : CORNER)));
  return { name, width, height, keys };
}

interface Line {
  readonly signs: string;
  readonly row: number;
  readonly from?: number;
  /** How many keys wide the first key and the last one are. */
  readonly first?: number;
  readonly last?: number;
}

function keysOf({ signs, row, from = 0, first = 1, last = 1 }: Line): Key[] {
  const lastAt = signs.length - 1;
  return Array.from(signs, (sign, at) => {
    const end = at === lastAt ? last : 1;
    const units = at === 0 ? first : end;
    const x = (from + (at === 0 ? 0 : first + at - 1)) * PITCH;
    return { x, y: row * PITCH, w: wide(units), h: KEY, turn: 0, sign, isRight: at > HAND };
  });
}

function standardLines({ rows, ends }: LayoutSigns): readonly Line[] {
  const [digits = "", upper = "", home = "", lower = ""] = rows.map((row, at) => row + (ends.at(at) ?? ""));
  return [
    { signs: `\`${digits}⌫`, row: 0, last: 2 },
    { signs: ` ${upper}\\`, row: 1, first: 1.5, last: 1.5 },
    { signs: ` ${home}↵`, row: 2, first: 1.75, last: 2.25 },
    { signs: `⇧${lower}⇧`, row: 3, first: 2.25, last: 2.75 },
    { signs: "␣", row: 4, from: 3.75, first: 6.25 },
  ];
}

function planckLines({ rows: [, upper = "", home = "", lower = ""], outer }: LayoutSigns): readonly Line[] {
  const plain = { signs: " ".repeat(HAND), row: 3 };
  return [
    { signs: ` ${upper}⌫`, row: 0 },
    { signs: ` ${home}${outer.at(-1) ?? ""}`, row: 1 },
    { signs: `⇧${lower}↵`, row: 2 },
    plain,
    { signs: "␣", row: 3, from: 5, first: 2 },
    { ...plain, from: 7 },
  ];
}

/** A keyboard in one piece. */
function rowsPart(lines: readonly Line[]): BoardPart {
  const keys = lines.flatMap(keysOf);
  return partOf("Rows", Math.max(...keys.map(({ x, w }) => x + w)), keys);
}

/** The signs of the outer column, row by row from the digits down. */
function outerSigns({ hasDigits, below }: HalfShape, { outer }: LayoutSigns, isRight: boolean): string {
  const [first = "", second = "", third = ""] = outer;
  // The keyboards with a row below the letters have more keys for signs.
  if (below !== undefined) return isRight ? `-\\${third}⇧` : "=  ⇧";
  const upper = hasDigits ? second : "⌫";
  return isRight ? `${first}${upper}${third}⇧` : "`  ⇧";
}

/** The rows of a half from its outer to its inner key, those of the thumb last. */
function halfRows(shape: HalfShape, layout: LayoutSigns, isRight: boolean): Key[][] {
  const { hasDigits, from = 0, outer = 1, below, more } = shape;
  const down = shape.down.split(" ").map(Number);
  const outers = down.length > HAND ? outerSigns(shape, layout, isRight) : "";
  const top = hasDigits ? 0 : 1;
  const plain = { w: KEY, h: KEY, turn: 0, sign: " ", isRight };
  const rows = layout.rows.slice(top).map((row, line) => {
    const inner = isRight ? Array.from(row.slice(HAND)).toReversed().join("") : row.slice(0, HAND);
    const signs = outers.charAt(line + top) + inner;
    return down.map((lower, column) => {
      const isOuter = column === 0;
      const x = from + (isOuter ? 0 : column + outer - 1) * PITCH;
      return { ...plain, x, y: line * PITCH + lower, w: wide(isOuter ? outer : 1), sign: signs.charAt(column) };
    });
  });
  const lowest = down.slice(0, below === undefined ? 0 : HAND).map((lower, at) => {
    return { ...plain, x: (below ?? 0) + at * PITCH, y: rows.length * PITCH + lower };
  });
  const sides = more.map(({ signs = "  ", ...key }) => ({ ...plain, ...key, sign: signs.charAt(isRight ? 1 : 0) }));
  return [...rows, lowest, sides];
}

function halfPart(shape: HalfShape, layout: LayoutSigns, isRight: boolean): BoardPart {
  const { axis } = shape;
  const rows = halfRows(shape, layout, isRight);
  if (!isRight) return partOf("Left half", axis, rows.flat());
  const mirrored = (key: Key): Key => ({ ...key, x: axis - key.x - key.w, turn: -key.turn });
  return partOf(
    "Right half",
    axis,
    rows.flatMap((row) => row.toReversed().map(mirrored)),
  );
}

/** The keys of a keyboard at their places, each part row by row from left to right. */
export function partsOf({ keyboard, layout }: ChosenKeyboard): readonly BoardPart[] {
  const signs = signsOf(layout);
  const shape = HALVES.get(keyboard);
  if (shape !== undefined) return [halfPart(shape, signs, false), halfPart(shape, signs, true)];
  return [rowsPart(keyboard === "planck" ? planckLines(signs) : standardLines(signs))];
}
