import { ENTER_SIGN } from "../../../shared/enter-sign";
import { type LetterLookEnum, type TextLine, visibleLines } from "../model";

// The current letter is `relative` too: its line is drawn over the wrong letter before it.
const LOOKS: ReadonlyMap<LetterLookEnum, string> = new Map([
  ["right", "text-text"],
  ["wrong", "typed-below relative rounded-letter bg-danger-soft text-danger"],
  ["corrected", "text-text underline decoration-warning decoration-2 underline-offset-8"],
  ["current", "relative -ml-0.5 border-l-2 border-accent text-text-muted"],
  ["coming", "text-text-muted"],
]);

interface TextToTypeProps {
  readonly lines: readonly TextLine[];
  /** The place of the current letter. */
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  readonly wrongLetterAt: (place: number) => string | undefined;
}

/** The lines around the cursor, every letter with its look; a wrong one stands below the letter to type. */
export function TextToType({ lines, cursor, lookOf, wrongLetterAt }: TextToTypeProps) {
  return (
    <div role="group" aria-label="Text to type" className="font-code text-typing whitespace-pre">
      {visibleLines(lines, cursor).map(({ start, letters }) => (
        <div key={start}>
          {Array.from(letters, (letter, at) => {
            const look = lookOf(start + at);
            const size = letter === ENTER_SIGN ? "text-sign" : "";
            return (
              <span
                key={start + at}
                data-look={look}
                data-typed={wrongLetterAt(start + at)}
                className={`${LOOKS.get(look) ?? ""} ${size}`}
              >
                {letter}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
}
