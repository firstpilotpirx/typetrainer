import { type Key, keyOf, keysOf, type Layout } from "./shapes";

const PLAIN = "border-border bg-surface text-text-muted";
const NEXT = "border-accent bg-accent text-on-accent font-semibold";
const mixed = (colour: string) => `color-mix(in srgb, var(--color-${colour}) 45%, var(--color-surface))`;

export interface Marks {
  readonly next?: string | undefined;
  /** Every held key and whether it is right. */
  readonly held?: ReadonlyMap<string, boolean>;
}

/** The one picture of a keyboard: the keys at their places, each with its look. */
export function Keyboard({ board, layout, next, held = new Map() }: Marks & { readonly board: string; readonly layout: Layout }) {
  const keys = keysOf(board, layout);
  const width = Math.max(...keys.map(({ x, w = 52 }) => x + w));
  const height = Math.max(...keys.map(({ y, h = 52, turn = 0 }) => y + h + (turn === 0 ? 0 : 12)));
  const wanted = next === undefined ? undefined : keyOf(next);
  const target = keys.find(({ sign }) => sign !== "" && sign === wanted?.key);
  // Shift of the other hand.
  const shifts = keys.filter(({ sign }) => sign === "⇧");
  const shift = wanted?.shift && target ? (target.x > width / 2 ? shifts[0] : shifts.at(-1)) : undefined;
  const look = (key: Key) => {
    const right = key.sign === "" ? undefined : held.get(key.sign);
    if (right !== undefined) return { className: "border-border text-text font-semibold", style: { background: mixed(right ? "success" : "danger"), borderColor: `var(--color-${right ? "success" : "danger"})` } };
    return { className: key === target || key === shift ? NEXT : PLAIN, style: {} };
  };
  return (
    <div className="flex flex-col items-center gap-2">
      <div className="rounded-[12px] border border-border px-6 py-6">
        <div className="relative" style={{ width, height }}>
          {keys.map((key, at) => {
            const { className, style } = look(key);
            const { x, y, w = 52, h = 52, turn = 0, sign } = key;
            return (
              <span key={at} className={`absolute flex items-center justify-center rounded-[8px] border font-code text-[16px] ${className}`}
                style={{ left: x, top: y, width: w, height: h, rotate: `${String(turn)}deg`, ...style }}>{sign}</span>
            );
          })}
        </div>
      </div>
      <p className="h-5 text-[13px] text-text-muted">{wanted && !target ? `This keyboard has no key for “${next ?? ""}”.` : ""}</p>
    </div>
  );
}
