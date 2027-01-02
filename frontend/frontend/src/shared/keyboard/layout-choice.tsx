import { OptionRow } from "../ui/choice-group";
import type { KeyboardChoice } from "./keyboard-choice";
import { LAYOUTS } from "./layouts";

interface LayoutChoiceProps {
  readonly choice: KeyboardChoice;
}

/** The layout of the letters, the same wherever it is chosen. */
export function LayoutChoice({ choice: { layout, onChoose } }: LayoutChoiceProps) {
  return (
    <OptionRow
      label="Layout"
      options={LAYOUTS}
      chosen={layout}
      onChoose={(chosen) => {
        onChoose({ layout: chosen });
      }}
    />
  );
}
