import type { CSSProperties } from "react";
import type { SpotRowResponse } from "../api";
import { mixed, type Shown, type TintOf } from "./key-tint";
import { PlainKey } from "./plain-key";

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
  readonly place: CSSProperties;
}

const NUMBER = { fontSize: "var(--text-key)" };

function wordsOf({ right, speed }: SpotRowResponse): Readonly<Record<Shown, string>> {
  return { accuracy: `${String(Math.round(right))} %`, speed: speed === undefined ? "–" : String(Math.round(speed)) };
}

/** A letter with its numbers is a button; every other key is only drawn. */
export function KeyCap({ name, keys, place }: KeyCapProps) {
  const letter = keys.letters.get(name);
  if (letter === undefined) return <PlainKey sign={name} place={place} />;
  const { shown, picked, onPick } = keys;
  const { accuracy, speed } = wordsOf(letter);
  const numbers = letter.speed === undefined ? accuracy : `${accuracy}, ${speed} wpm`;
  return (
    <button
      type="button"
      aria-label={`${name}: ${numbers}`}
      aria-pressed={picked === undefined ? undefined : picked === name}
      className={`absolute flex cursor-pointer flex-col items-center justify-center border ${picked === name ? "border-accent" : "border-border"}`}
      style={{ ...place, lineHeight: 1, background: mixed("danger", keys.tintOf(letter)) }}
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
