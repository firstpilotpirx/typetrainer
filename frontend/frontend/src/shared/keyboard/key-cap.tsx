import type { CSSProperties } from "react";
import type { SpotRowResponse } from "../api";
import type { Shown, TintOf } from "./key-tint";

/** What every key of the picture knows. */
export interface Keys {
  readonly letters: ReadonlyMap<string, SpotRowResponse>;
  readonly shown: Shown;
  readonly tintOf: TintOf;
  /** The letter whose key is marked; nothing when a click marks none. */
  readonly picked: string | undefined;
  readonly onPick: (name: string) => void;
}

interface KeyCapProps {
  /** The sign on the key; a space for none. */
  readonly name: string;
  readonly keys: Keys;
  readonly style?: CSSProperties;
}

const SHAPE = { flexShrink: 0, width: "3.25rem", height: "3.25rem", borderRadius: "var(--radius-key)", lineHeight: 1 };
const PLAIN = { opacity: 0.6, fontSize: "var(--text-mark)" };
const NUMBER = { fontSize: "var(--text-key)" };

function wordsOf({ right, speed }: SpotRowResponse): Readonly<Record<Shown, string>> {
  return { accuracy: `${String(Math.round(right))} %`, speed: speed === undefined ? "–" : String(Math.round(speed)) };
}

/** A letter with its numbers is a button; every other key is only drawn. */
export function KeyCap({ name, keys, style }: KeyCapProps) {
  const letter = keys.letters.get(name);
  if (letter === undefined) {
    return (
      <span
        className="relative flex items-center justify-center border border-border font-code text-text-muted"
        style={{ ...SHAPE, ...PLAIN, ...style }}
      >
        {name.trim()}
      </span>
    );
  }
  const { shown, picked, onPick } = keys;
  const { accuracy, speed } = wordsOf(letter);
  const numbers = letter.speed === undefined ? accuracy : `${accuracy}, ${speed} wpm`;
  const background = `color-mix(in srgb, var(--color-danger) ${String(keys.tintOf(letter))}%, var(--color-surface))`;
  return (
    <button
      type="button"
      aria-label={`${name}: ${numbers}`}
      aria-pressed={picked === undefined ? undefined : picked === name}
      className={`relative flex cursor-pointer flex-col items-center justify-center border ${picked === name ? "border-accent" : "border-border"}`}
      style={{ ...SHAPE, background, ...style }}
      onClick={() => {
        onPick(name);
      }}
    >
      <span className="font-code text-tile font-semibold" style={{ lineHeight: 1 }}>
        {name}
      </span>
      <span className="mt-1 tabular-nums" style={NUMBER}>
        {shown === "accuracy" ? accuracy : speed}
      </span>
    </button>
  );
}
