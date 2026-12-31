import type { MistakePracticeResponse, PracticeResponse } from "../../../shared/api";
import { OptionRow } from "../../../shared/ui/choice-group";
import { MODES, type PracticeChoice } from "../model";
import { FullPractice } from "./full-practice";
import { MistakePractice } from "./mistake-practice";

interface PracticeScreenProps {
  readonly choice: PracticeChoice;
  /** What can be chosen; nothing until it is known. */
  readonly groups: PracticeResponse | undefined;
  /** The worst mistakes of every kind; nothing until they are known. */
  readonly mistakes: MistakePracticeResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

/** What to train: everything the user picks, or the user's mistakes. */
export function PracticeScreen({ choice, groups, mistakes, onChange, onStart }: PracticeScreenProps) {
  return (
    <div className="mx-auto flex max-w-199 flex-col gap-4 py-8">
      <div>
        <OptionRow
          label="Practice"
          options={MODES}
          chosen={choice.mode}
          onChoose={(mode) => {
            onChange({ ...choice, mode });
          }}
        />
      </div>
      {choice.mode === "full" ? (
        <FullPractice choice={choice} groups={groups} onChange={onChange} onStart={onStart} />
      ) : (
        <MistakePractice choice={choice} mistakes={mistakes} onChange={onChange} onStart={onStart} />
      )}
    </div>
  );
}
