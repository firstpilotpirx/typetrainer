import type { MistakePracticeResponse } from "../../../shared/api";
import { OptionRow } from "../../../shared/ui/choice-group";
import { MISTAKE_KINDS, type PracticeChoice } from "../model";
import { MistakeList } from "./mistake-list";
import { StartPractice } from "./start-practice";

interface MistakePracticeProps {
  readonly choice: PracticeChoice;
  /** The mistakes of every kind; nothing until they are known. */
  readonly mistakes: MistakePracticeResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

/** Practice of the worst mistakes, which the trainer picks, from single keys to words. */
export function MistakePractice({ choice, mistakes, onChange, onStart }: MistakePracticeProps) {
  const list = new Map(Object.entries(mistakes ?? {})).get(choice.of);
  const canStart = list?.state === "found";
  return (
    <>
      <div>
        <OptionRow
          label="Which mistakes"
          options={MISTAKE_KINDS}
          chosen={choice.of}
          onChoose={(of) => {
            onChange({ ...choice, of });
          }}
        />
      </div>
      {list !== undefined && <MistakeList list={list} />}
      <StartPractice
        canStart={canStart}
        hint={canStart ? "Each mistake goes from keys to words. A line with few mistakes opens the next step." : ""}
        onStart={onStart}
      />
    </>
  );
}
