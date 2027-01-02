import { partsOf } from "./board-parts";
import { marksOf } from "./key-marks";
import type { ChosenKeyboard } from "./keyboard-choice";
import { Picture } from "./picture";
import { PlainKey } from "./plain-key";

interface MarkedKeyboardProps {
  readonly choice: ChosenKeyboard;
  /** The letter to type next: a space and the sign of Enter are letters too. */
  readonly next?: string | undefined;
  /**
   * Every held key and whether it is right: the letter that arrived, `Backspace`, `ShiftLeft` or `ShiftRight`. A name
   * without a key is not shown.
   */
  readonly held: ReadonlyMap<string, boolean>;
}

/** The keyboard without numbers, with the key to press next and the held ones. */
export function MarkedKeyboard({ choice, next, held }: MarkedKeyboardProps) {
  const parts = partsOf(choice);
  const { marks, isMissing } = marksOf(parts, next, held);
  return (
    <section aria-label="Keyboard" className="flex flex-col items-center gap-2" style={{ maxWidth: "100%" }}>
      <Picture parts={parts} draw={(key, place) => <PlainKey sign={key.sign} mark={marks.get(key)} place={place} />} />
      <p className="text-body text-text-muted" style={{ height: "1.25rem" }}>
        {isMissing && next !== undefined ? `This keyboard has no key for “${next}”.` : ""}
      </p>
    </section>
  );
}
