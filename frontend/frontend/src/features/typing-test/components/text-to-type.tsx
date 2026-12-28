import { type LetterLookEnum, visibleLines } from "../model";

const LOOKS: ReadonlyMap<LetterLookEnum, string> = new Map([
  ["right", "text-text"],
  ["wrong", "rounded-letter bg-danger-soft text-danger"],
  ["corrected", "text-text underline decoration-warning decoration-2 underline-offset-8"],
  ["current", "-ml-0.5 border-l-2 border-accent text-text-muted"],
  ["coming", "text-text-muted"],
]);

interface TextToTypeProps {
  readonly text: string;
  /** The place of the current letter. */
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
}

/** The lines around the cursor, every letter with its look. */
export function TextToType({ text, cursor, lookOf }: TextToTypeProps) {
  return (
    <div role="group" aria-label="Text to type" className="font-code text-typing whitespace-pre">
      {visibleLines(text, cursor).map(({ start, letters }) => (
        <div key={start}>
          {Array.from(letters, (letter, at) => {
            const look = lookOf(start + at);
            return (
              <span key={start + at} data-look={look} className={LOOKS.get(look)}>
                {letter}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
}
