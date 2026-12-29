import { Kbd } from "../../../shared/ui/kbd";
import { type LetterLookEnum, timeText } from "../model";
import { LengthChoice } from "./length-choice";
import { TextToType } from "./text-to-type";

export interface TypingScreenProps {
  /** What is trained; nothing in a normal test. */
  readonly title?: string | undefined;
  readonly text: string;
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  readonly secondsLeft: number;
  /** The clock runs: the first letter was typed. */
  readonly started: boolean;
  readonly seconds: number;
  readonly onSecondsChange: (seconds: number) => void;
}

/** The typing screen: nothing but the time left and the text. */
export function TypingScreen(props: TypingScreenProps) {
  const { title, text, cursor, lookOf, secondsLeft, started, seconds, onSecondsChange } = props;
  return (
    <div className="flex min-h-155 flex-col justify-center">
      <div className="mx-auto flex w-fit flex-col">
        <div className="mb-1.25 flex flex-wrap justify-between">
          <span
            role="timer"
            aria-label="Time left"
            className={`flex h-10 items-center font-code text-timer tabular-nums ${started ? "text-accent" : "text-text-muted"}`}
          >
            {timeText(secondsLeft)}
          </span>
          <div className={`flex flex-wrap items-start justify-end gap-x-3 ${started ? "invisible" : ""}`}>
            {title !== undefined && (
              <p className="flex h-10 items-center text-small text-text-muted">
                <span title={title} className="max-w-60 truncate">
                  {title}
                </span>
              </p>
            )}
            <LengthChoice seconds={seconds} onChoose={onSecondsChange} />
          </div>
        </div>
        <TextToType text={text} cursor={cursor} lookOf={lookOf} />
        <p className={`mt-6 text-center text-small text-text-muted ${started ? "opacity-40" : ""}`}>
          {started ? "" : "Start typing · "}
          <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
        </p>
      </div>
    </div>
  );
}
