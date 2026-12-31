import type { PracticeGroupResponse } from "../../../shared/api";
import { OptionRow } from "../../../shared/ui/choice-group";
import { Switch } from "../../../shared/ui/switch";
import { chooseGroup, chooseKind, groupLabel, hasCapitals, KINDS, type PracticeChoice } from "../model";

interface KindAndGroupProps {
  readonly choice: PracticeChoice;
  /** The groups of the chosen kind. */
  readonly offered: readonly PracticeGroupResponse[];
  readonly onChange: (choice: PracticeChoice) => void;
}

function KindRow({ choice, onChange }: Omit<KindAndGroupProps, "offered">) {
  const { what, capitals } = choice;
  return (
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
        <Switch
          label="Capitals"
          isOn={capitals}
          onChange={({ currentTarget }) => {
            onChange({ ...choice, capitals: currentTarget.checked });
          }}
        />
      )}
    </div>
  );
}

function GroupRow({ choice, offered, onChange }: KindAndGroupProps) {
  return (
    <div>
      <OptionRow
        label="Group"
        options={offered.map(({ id }) => [id, groupLabel(choice.what, id)])}
        chosen={choice.group}
        onChoose={(id) => {
          onChange(chooseGroup(choice, id));
        }}
      />
    </div>
  );
}

/** The kind of practice and its group. */
export function KindAndGroup({ choice, offered, onChange }: KindAndGroupProps) {
  return (
    <div className="flex flex-col gap-4">
      <KindRow choice={choice} onChange={onChange} />
      {offered.length > 0 && <GroupRow choice={choice} offered={offered} onChange={onChange} />}
    </div>
  );
}
