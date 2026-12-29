import type { PracticeGroupResponse } from "../../../shared/api";
import { type PracticeChoice, toggleItem } from "../model";
import { ItemChoice } from "./item-choice";
import { StartPractice } from "./start-practice";

interface RandomPracticeProps {
  readonly choice: PracticeChoice;
  /** The chosen group; nothing until the groups are known. */
  readonly group: PracticeGroupResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

function hintOf({ items, available }: PracticeGroupResponse, hasChosen: boolean): string {
  if (!available) return "The word list has no such word";
  if (hasChosen) return "Only the chosen ones";
  return items.length > 0 ? "Random from this group; click to choose only some" : "Random from this group";
}

/** Practice of a whole group, or of single items of it. */
export function RandomPractice({ choice, group, onChange, onStart }: RandomPracticeProps) {
  const { chosen } = choice;
  return (
    <>
      {group !== undefined && group.items.length > 0 && (
        <ItemChoice
          items={group.items}
          chosen={chosen}
          onToggle={(item) => {
            onChange(toggleItem(choice, item));
          }}
        />
      )}
      <StartPractice
        look="small"
        canStart={group?.available === true}
        hint={group === undefined ? "" : hintOf(group, chosen.length > 0)}
        onStart={onStart}
      />
    </>
  );
}
