import { Select } from "../ui/select";
import type { KeyboardChoice } from "./keyboard-choice";
import { BOARD_GROUPS } from "./shapes";

interface KeyboardSelectProps {
  readonly choice: KeyboardChoice;
}

/** The list of the keyboards, the same wherever one is chosen. */
export function KeyboardSelect({ choice: { keyboard, onChoose } }: KeyboardSelectProps) {
  return (
    <Select
      label="Keyboard"
      groups={BOARD_GROUPS}
      chosen={keyboard}
      onChoose={(chosen) => {
        onChoose({ keyboard: chosen });
      }}
    />
  );
}
