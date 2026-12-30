import { useState } from "react";
import type { SpotRowResponse } from "../api";
import { OptionRow } from "../ui/choice-group";
import { Select } from "../ui/select";
import { BOARDS, halvesOf, LAYOUTS, LETTERS, rowsOf } from "./boards";
import { DactylBoard } from "./dactyl-board";
import type { Keys } from "./key-cap";
import { type Shown, tintsOf } from "./key-tint";
import type { KeyboardChoice } from "./keyboard-choice";
import { StandardBoard } from "./standard-board";

const SHOWN = [
  ["accuracy", "Accuracy"],
  ["speed", "Speed"],
] as const;

interface ChoicesProps {
  readonly choice: KeyboardChoice;
  readonly shown: Shown;
  readonly onShow: (shown: Shown) => void;
}

function Choices({ choice, shown, onShow }: ChoicesProps) {
  const { keyboard, layout, onChoose } = choice;
  return (
    <div className="flex flex-wrap items-center gap-3">
      <OptionRow label="What the colour shows" options={SHOWN} chosen={shown} onChoose={onShow} />
      <OptionRow
        label="Layout"
        options={LAYOUTS}
        chosen={layout}
        onChoose={(chosen) => {
          onChoose({ layout: chosen });
        }}
      />
      <Select
        label="Keyboard"
        options={BOARDS}
        chosen={keyboard}
        onChoose={(chosen) => {
          onChoose({ keyboard: chosen });
        }}
      />
    </div>
  );
}

interface KeyboardMapProps {
  /** The letters with enough samples. */
  readonly letters: readonly SpotRowResponse[];
  readonly choice: KeyboardChoice;
  /** What a click on a letter does. */
  readonly hint: string;
  /** The marked letter, empty while there is none; left out where a click marks no letter. */
  readonly picked?: string | undefined;
  readonly onPick: (name: string) => void;
}

/** Every letter at its place on the user's keyboard: the redder its key, the weaker it is. */
export function KeyboardMap({ letters, choice, hint, picked, onPick }: KeyboardMapProps) {
  const [shown, setShown] = useState<Shown>("accuracy");
  const known = letters.filter(({ name }) => LETTERS.has(name));
  if (known.length === 0) return null;
  const { keyboard, layout } = choice;
  const byName = new Map(known.map((letter) => [letter.name, letter]));
  const keys: Keys = { letters: byName, shown, tintOf: tintsOf(known, shown), picked, onPick };
  return (
    <section aria-label="Keyboard" className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-tile font-semibold">Keyboard</h2>
        <Choices choice={choice} shown={shown} onShow={setShown} />
      </div>
      <div className="overflow-x-auto rounded-card border border-border">
        <div className="mx-auto" style={{ width: "max-content", padding: "1.75rem 1.5rem 1.5rem" }}>
          {keyboard === "standard" ? (
            <StandardBoard rows={rowsOf(layout)} keys={keys} />
          ) : (
            <DactylBoard halves={halvesOf(keyboard, layout)} keys={keys} />
          )}
        </div>
      </div>
      <p className="text-small text-text-muted">The redder a key, the weaker the letter. {hint}</p>
    </section>
  );
}
