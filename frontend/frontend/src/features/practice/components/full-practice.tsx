import type { PracticeGroupResponse, PracticeResponse } from "../../../shared/api";
import { type PracticeChoice, toggleItem } from "../model";
import { ItemChoice } from "./item-choice";
import { KindAndGroup } from "./kind-and-group";
import { StartPractice } from "./start-practice";

interface FullPracticeProps {
  readonly choice: PracticeChoice;
  /** The groups of every kind; nothing until they are known. */
  readonly groups: PracticeResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

function hintOf({ items, available }: PracticeGroupResponse, hasChosen: boolean): string {
  if (!available) return "The word list has no such word";
  if (hasChosen) return "Only the chosen ones";
  return items.length > 0 ? "Random from this group; click to choose only some" : "Random from this group";
}

/** Practice of anything the user picks: a kind, one of its groups, or single items of the group. */
export function FullPractice({ choice, groups, onChange, onStart }: FullPracticeProps) {
  const { chosen } = choice;
  const offered = groups?.[choice.what] ?? [];
  const group = offered.find(({ id }) => id === choice.group);
  return (
    <>
      <KindAndGroup choice={choice} offered={offered} onChange={onChange} />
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
        canStart={group?.available === true}
        hint={group === undefined ? "" : hintOf(group, chosen.length > 0)}
        onStart={onStart}
      />
    </>
  );
}
