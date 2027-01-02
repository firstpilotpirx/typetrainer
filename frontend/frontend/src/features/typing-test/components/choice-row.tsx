import type { SyntheticEvent } from "react";
import { type KeyboardChoice, KeyboardSelect, LayoutChoice } from "../../../shared/keyboard";
import { Switch } from "../../../shared/ui/switch";

export interface ChoiceRowProps {
  /** The clock runs: only the switch of the keyboard stays. */
  readonly started: boolean;
  readonly isKeyboardShown: boolean;
  readonly onKeyboardShownChange: (isShown: boolean) => void;
  readonly choice: KeyboardChoice;
  readonly enterAtLineEnd: boolean;
  readonly onEnterAtLineEndChange: (enterAtLineEnd: boolean) => void;
}

interface RowSwitchProps {
  readonly label: string;
  readonly isOn: boolean;
  readonly onChange: (isOn: boolean) => void;
}

function RowSwitch({ label, isOn, onChange }: RowSwitchProps) {
  return (
    <Switch
      label={label}
      isLabelLast
      isOn={isOn}
      onChange={({ currentTarget }) => {
        onChange(currentTarget.checked);
      }}
    />
  );
}

/** The next key is a letter of the test, whatever was chosen. */
function giveFocusBack({ target }: SyntheticEvent): void {
  if (target instanceof HTMLElement) target.blur();
}

const ROW = "mt-5 flex flex-wrap items-center justify-center gap-6";

/**
 * What can be chosen under the hint. Above the keyboard it keeps its height while the clock runs; without the keyboard it
 * takes none. So nothing moves at the first letter.
 */
export function ChoiceRow(props: ChoiceRowProps) {
  const { started, isKeyboardShown, choice } = props;
  const keyboard = <RowSwitch label="Keyboard" isOn={isKeyboardShown} onChange={props.onKeyboardShownChange} />;
  return (
    <div className="relative" onChange={giveFocusBack}>
      <div
        className={`${ROW} ${isKeyboardShown ? "" : "absolute inset-x-0"}`}
        style={{ rowGap: "0.75rem", visibility: started ? "hidden" : undefined }}
      >
        {keyboard}
        {isKeyboardShown && (
          <>
            <LayoutChoice choice={choice} />
            <KeyboardSelect choice={choice} />
          </>
        )}
        <RowSwitch
          label="Enter at the end of a line"
          isOn={props.enterAtLineEnd}
          onChange={props.onEnterAtLineEndChange}
        />
      </div>
      {started && (
        <div className={`${ROW} absolute inset-x-0`} style={isKeyboardShown ? { top: 0, bottom: 0 } : undefined}>
          {keyboard}
        </div>
      )}
    </div>
  );
}
