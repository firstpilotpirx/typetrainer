import { MarkedKeyboard } from "../../../shared/keyboard";
import { percentText } from "../../../shared/percent";
import { Kbd } from "../../../shared/ui/kbd";
import { type LetterLookEnum, type ShownSteps, type TextLine, timeText } from "../model";
import { ChoiceRow, type ChoiceRowProps } from "./choice-row";
import { LengthChoice } from "./length-choice";
import { Steps } from "./steps";
import { TextToType } from "./text-to-type";

export interface TypingScreenProps extends ChoiceRowProps {
  /** What is trained; nothing in a normal test. */
  readonly title?: string | undefined;
  readonly lines: readonly TextLine[];
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  /** The wrong letter that stands at a place, if any. */
  readonly wrongLetterAt: (place: number) => string | undefined;
  readonly secondsLeft: number;
  /** The time of a lesson: it is shown in place of the time left, and no length can be chosen. */
  readonly secondsPassed?: number | undefined;
  /** What the present line trains in practice by steps or a lesson. */
  readonly steps?: ShownSteps | undefined;
  readonly seconds: number;
  readonly onSecondsChange: (seconds: number) => void;
  /** The letter to type now; nothing after the whole text. */
  readonly next?: string | undefined;
  /** What each held key gave, and whether it is right. */
  readonly held: ReadonlyMap<string, boolean>;
}

/** What the present line trains. The place under the steps is that of the lengths: the text does not move. */
function StepsAndTitle({
  title,
  started,
  steps,
}: Pick<TypingScreenProps, "title" | "started"> & { readonly steps: ShownSteps }) {
  return (
    <div className="flex flex-col items-end gap-3.25">
      <Steps {...steps} />
      <p title={title} className="h-7 max-w-60 truncate text-small text-text-muted">
        {!started && title}
      </p>
    </div>
  );
}

/** What is trained and the length of the test; both keep their place while the clock runs. */
function LengthAndTitle({ title, started, seconds, onSecondsChange }: TypingScreenProps) {
  return (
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
  );
}

/** Which keys do what. */
function Hint({ started, steps }: Pick<TypingScreenProps, "started" | "steps">) {
  if (started && steps !== undefined) {
    return (
      <p className="mt-6 text-center text-text-muted">
        {steps.lastRight !== undefined && `Last line ${percentText(steps.lastRight)} · `}
        <Kbd>Esc</Kbd> finish
      </p>
    );
  }
  return (
    // As large in practice by steps as its hint while typing: nothing moves at the start.
    <p
      className={`mt-6 text-center text-text-muted ${steps === undefined ? "text-small" : ""} ${started ? "opacity-40" : ""}`}
    >
      {started ? "" : "Start typing · "}
      <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
    </p>
  );
}

/** The typing screen: nothing but the time and the text, and the keyboard for who wants it. */
export function TypingScreen(props: TypingScreenProps) {
  const { title, lines, cursor, lookOf, wrongLetterAt, secondsLeft, secondsPassed, started, steps } = props;
  const { isKeyboardShown } = props;
  const isLesson = secondsPassed !== undefined;
  return (
    <div className={`flex min-h-155 flex-col justify-center ${isKeyboardShown ? "py-8" : ""}`}>
      <div className="mx-auto flex w-fit flex-col">
        <div className="mb-1.25 flex flex-wrap justify-between">
          <span
            role="timer"
            aria-label={isLesson ? "Time passed" : "Time left"}
            className={`flex h-10 items-center font-code text-timer tabular-nums ${started ? "text-accent" : "text-text-muted"}`}
          >
            {timeText(secondsPassed ?? secondsLeft)}
          </span>
          {steps !== undefined && (started || isLesson) ? (
            <StepsAndTitle title={title} started={started} steps={steps} />
          ) : (
            <LengthAndTitle {...props} />
          )}
        </div>
        <TextToType lines={lines} cursor={cursor} lookOf={lookOf} wrongLetterAt={wrongLetterAt} />
        <Hint started={started} steps={steps} />
      </div>
      <ChoiceRow {...props} />
      {isKeyboardShown && (
        <div className="mt-5">
          <MarkedKeyboard choice={props.choice} next={props.next} held={props.held} />
        </div>
      )}
    </div>
  );
}
