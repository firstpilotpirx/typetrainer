import { type InputHTMLAttributes, useState } from "react";
import { isReadyLength, lengthName, READY_LENGTHS } from "../model";
import { LengthField } from "./length-field";

interface LengthOptionProps extends Pick<InputHTMLAttributes<HTMLInputElement>, "onChange" | "onClick" | "readOnly"> {
  readonly name: string;
  readonly checked: boolean;
}

function LengthOption({ name, ...input }: Readonly<LengthOptionProps>) {
  return (
    <label className="cursor-pointer rounded-control px-1 py-0.75 text-small font-medium whitespace-nowrap text-text-muted has-checked:bg-surface has-checked:text-text has-checked:shadow-raised has-focus-visible:outline-2 has-focus-visible:outline-accent sm:px-3">
      <input type="radio" name="test-length" className="sr-only" {...input} />
      {name}
    </label>
  );
}

interface LengthChoiceProps {
  /** The chosen length, in seconds. */
  readonly seconds: number;
  readonly onChoose: (seconds: number) => void;
}

/** The ready lengths and the button of a length of the user's own; the arrow keys move the choice. */
function LengthButtons({ seconds, onChoose, onCustom }: LengthChoiceProps & { readonly onCustom: () => void }) {
  const isCustom = !isReadyLength(seconds);
  return (
    <div
      role="radiogroup"
      aria-label="Length of the test"
      className="flex gap-0.5 rounded-control border border-border bg-background p-0.5"
    >
      {READY_LENGTHS.map((length) => (
        <LengthOption
          key={length}
          name={lengthName(length)}
          checked={length === seconds}
          onChange={(event) => {
            // The next key is a letter of the test, not a move of the choice.
            event.currentTarget.blur();
            onChoose(length);
          }}
        />
      ))}
      {/* A click opens the field also when the button is checked already, which is no change. */}
      <LengthOption name={isCustom ? lengthName(seconds) : "Custom"} checked={isCustom} readOnly onClick={onCustom} />
    </div>
  );
}

/** How long the next test lasts; the place of the field is kept while it is closed. */
export function LengthChoice({ seconds, onChoose }: LengthChoiceProps) {
  const [entering, setEntering] = useState(false);
  const open = () => {
    setEntering(true);
  };
  const close = () => {
    setEntering(false);
  };
  return (
    <div className="flex flex-col items-end gap-3.25">
      <div className="flex h-10 items-center">
        <LengthButtons seconds={seconds} onChoose={onChoose} onCustom={open} />
      </div>
      <div className="h-7">{entering && <LengthField seconds={seconds} onChoose={onChoose} onClose={close} />}</div>
    </div>
  );
}
