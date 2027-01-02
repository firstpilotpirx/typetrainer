import type { CSSProperties } from "react";
import type { Mark } from "./key-marks";
import { mixed } from "./key-tint";

const PLAIN = "border-border bg-surface text-text-muted";
const HELD = "font-semibold text-text";
const LOOKS: ReadonlyMap<Mark, string> = new Map([
  ["next", "border-accent bg-accent font-semibold text-on-accent"],
  ["right", HELD],
  ["wrong", HELD],
]);
/** How many percent of its colour a held key has: its sign stays readable. */
const HELD_TINT = 45;

interface PlainKeyProps {
  /** A space for none. */
  readonly sign: string;
  readonly mark?: Mark | undefined;
  readonly place: CSSProperties;
}

/** A key that is only drawn. */
export function PlainKey({ sign, mark, place }: PlainKeyProps) {
  const held = mark === "next" ? undefined : mark;
  const colour = held === "right" ? "success" : "danger";
  const look = held && { background: mixed(colour, HELD_TINT), borderColor: `var(--color-${colour})` };
  return (
    <span
      aria-current={mark === "next" ? true : undefined}
      data-held={held}
      className={`absolute flex items-center justify-center border font-code text-mark ${mark === undefined ? PLAIN : (LOOKS.get(mark) ?? PLAIN)}`}
      style={{ ...place, ...look }}
    >
      {sign.trim()}
    </span>
  );
}
