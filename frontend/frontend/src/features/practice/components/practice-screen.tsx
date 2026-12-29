import type { PracticeGroupResponse, PracticeResponse } from "../../../shared/api";
import { chooseGroup, chooseKind, groupLabel, hasCapitals, KINDS, type PracticeChoice, toggleItem } from "../model";
import { CapitalsSwitch } from "./capitals-switch";
import { ItemChoice } from "./item-choice";
import { OptionRow } from "./option-row";
import { StartPractice } from "./start-practice";

interface PracticeScreenProps {
  readonly choice: PracticeChoice;
  /** What can be chosen; nothing until it is known. */
  readonly groups: PracticeResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

interface KindAndGroupProps extends Pick<PracticeScreenProps, "choice" | "onChange"> {
  /** The groups of the chosen kind. */
  readonly offered: readonly PracticeGroupResponse[];
}

function groupsOf(groups: PracticeResponse | undefined, { what }: PracticeChoice): readonly PracticeGroupResponse[] {
  return new Map(Object.entries(groups ?? {})).get(what) ?? [];
}

/** The kind of practice and its group. */
function KindAndGroup({ choice, offered, onChange }: KindAndGroupProps) {
  const { what, capitals } = choice;
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <OptionRow
          label="What to train"
          options={KINDS}
          chosen={what}
          onChoose={(kind) => {
            onChange(chooseKind(choice, kind));
          }}
        />
        {hasCapitals(what) && (
          <CapitalsSwitch
            isOn={capitals}
            onChange={(isOn) => {
              onChange({ ...choice, capitals: isOn });
            }}
          />
        )}
      </div>
      {offered.length > 0 && (
        <OptionRow
          label="Group"
          options={offered.map(({ id }) => [id, groupLabel(what, id)])}
          chosen={choice.group}
          onChoose={(id) => {
            onChange(chooseGroup(choice, id));
          }}
        />
      )}
    </div>
  );
}

/** What to train: a kind, one of its groups, and single items of the group. */
export function PracticeScreen({ choice, groups, onChange, onStart }: PracticeScreenProps) {
  const { chosen } = choice;
  const offered = groupsOf(groups, choice);
  const group = offered.find(({ id }) => id === choice.group);
  return (
    <div className="mx-auto flex max-w-215 flex-col gap-4 py-6">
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
      <StartPractice group={group} hasChosen={chosen.length > 0} onStart={onStart} />
    </div>
  );
}
