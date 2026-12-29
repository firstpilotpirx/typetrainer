import { Kbd } from "../../../shared/ui/kbd";
import type { LetterLookEnum, TestSeconds } from "../model";
import { LengthChoice } from "./length-choice";
import { TextToType } from "./text-to-type";

export interface TypingScreenProps {
  readonly text: string;
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  readonly secondsLeft: number;
  /** The clock runs: the first letter was typed. */
  readonly started: boolean;
  readonly seconds: TestSeconds;
  readonly onSecondsChange: (seconds: TestSeconds) => void;
}

/** The typing screen: nothing but the time left and the text. */
export function TypingScreen(props: TypingScreenProps) {
  const { text, cursor, lookOf, secondsLeft, started, seconds, onSecondsChange } = props;
  return (
    <div className="flex min-h-155 flex-col justify-center">
      <div className="mx-auto flex w-fit flex-col gap-6">
        <div className="flex h-10 flex-wrap items-center justify-between">
          <span
            role="timer"
            aria-label="Seconds left"
            className={`font-code text-timer tabular-nums ${started ? "text-accent" : "text-text-muted"}`}
          >
            {secondsLeft}
          </span>
          <div className={started ? "invisible" : ""}>
            <LengthChoice seconds={seconds} onChoose={onSecondsChange} />
          </div>
        </div>
        <TextToType text={text} cursor={cursor} lookOf={lookOf} />
        <p className={`text-center text-small text-text-muted ${started ? "opacity-40" : ""}`}>
          {started ? "" : "Start typing · "}
          <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
        </p>
      </div>
    </div>
  );
}
