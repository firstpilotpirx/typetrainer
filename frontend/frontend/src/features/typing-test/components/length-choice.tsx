import { useState } from "react";
import { ChoiceGroup, ChoiceOption } from "../../../shared/ui/choice-group";
import { isReadyLength, lengthName, READY_LENGTHS } from "../model";
import { LengthField } from "./length-field";

const GROUP = "test-length";

interface LengthChoiceProps {
  /** The chosen length, in seconds. */
  readonly seconds: number;
  readonly onChoose: (seconds: number) => void;
}

/** The ready lengths and the button of a length of the user's own; the arrow keys move the choice. */
function LengthButtons({ seconds, onChoose, onCustom }: LengthChoiceProps & { readonly onCustom: () => void }) {
  const isCustom = !isReadyLength(seconds);
  return (
    <ChoiceGroup label="Length of the test">
      {READY_LENGTHS.map((length) => (
        <ChoiceOption
          key={length}
          group={GROUP}
          look="raised"
          label={lengthName(length)}
          checked={length === seconds}
          onChange={(event) => {
            // The next key is a letter of the test, not a move of the choice.
            event.currentTarget.blur();
            onChoose(length);
          }}
        />
      ))}
      {/* A click opens the field also when the button is checked already, which is no change. */}
      <ChoiceOption
        group={GROUP}
        look="raised"
        label={isCustom ? lengthName(seconds) : "Custom"}
        checked={isCustom}
        readOnly
        onClick={onCustom}
      />
    </ChoiceGroup>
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
