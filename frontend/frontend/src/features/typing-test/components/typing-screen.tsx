import { Kbd } from "../../../shared/ui/kbd";
import { Switch } from "../../../shared/ui/switch";
import { type LetterLookEnum, type TextLine, timeText } from "../model";
import { LengthChoice } from "./length-choice";
import { TextToType } from "./text-to-type";

export interface TypingScreenProps {
  /** What is trained; nothing in a normal test. */
  readonly title?: string | undefined;
  readonly lines: readonly TextLine[];
  readonly cursor: number;
  readonly lookOf: (place: number) => LetterLookEnum;
  readonly secondsLeft: number;
  /** The clock runs: the first letter was typed. */
  readonly started: boolean;
  readonly seconds: number;
  readonly onSecondsChange: (seconds: number) => void;
  readonly enterAtLineEnd: boolean;
  readonly onEnterAtLineEndChange: (enterAtLineEnd: boolean) => void;
}

interface LineEndSwitchProps {
  readonly isOn: boolean;
  readonly onChange: (isOn: boolean) => void;
}

/** Stands under the hint and takes no height: the screen does not move when it goes. */
function LineEndSwitch({ isOn, onChange }: LineEndSwitchProps) {
  return (
    <div className="relative">
      <div className="absolute inset-x-0 mt-5 flex justify-center">
        <Switch
          label="Enter at the end of a line"
          isOn={isOn}
          onChange={({ currentTarget }) => {
            // The next key is a letter of the test.
            currentTarget.blur();
            onChange(currentTarget.checked);
          }}
        />
      </div>
    </div>
  );
}

/** The typing screen: nothing but the time left and the text. */
export function TypingScreen(props: TypingScreenProps) {
  const { title, lines, cursor, lookOf, secondsLeft, started, seconds, onSecondsChange } = props;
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
        <TextToType lines={lines} cursor={cursor} lookOf={lookOf} />
        <p className={`mt-6 text-center text-small text-text-muted ${started ? "opacity-40" : ""}`}>
          {started ? "" : "Start typing · "}
          <Kbd>Tab</Kbd> new text · <Kbd>Esc</Kbd> finish
        </p>
        {!started && <LineEndSwitch isOn={props.enterAtLineEnd} onChange={props.onEnterAtLineEndChange} />}
      </div>
    </div>
  );
}
